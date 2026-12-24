//! Hybrid mode: request handlers are interpreted from source by rustlive, while
//! actix, sqlx, sessions, password hashing and the email client stay compiled.
use crate::authentication::{self, AuthError, Credentials, UserId};
use crate::domain::SubscriberEmail;
use crate::email_client::EmailClient;
use crate::idempotency::{self, IdempotencyKey, NextAction};
use crate::startup::ApplicationBaseUrl;
use actix_session::{Session, SessionExt};
use actix_web::error::{InternalError, QueryPayloadError, UrlencodedError};
use actix_web::http::StatusCode;
use actix_web::{web, FromRequest, HttpMessage, HttpRequest, HttpResponse, HttpResponseBuilder};
use actix_web_flash_messages::{FlashMessage, IncomingFlashMessages};
use chrono::{DateTime, Utc};
use corosensei::{stack::DefaultStack, Coroutine, CoroutineResult, Yielder};
use rand::{distributions::Alphanumeric, Rng};
use rustlive::eval::{un, Ctl, Fut, Host, In, R};
use rustlive::prog::{generic, ty_name, Prog};
use rustlive::value::*;
use rustlive::{files, module, parse, stamp, Stamp};
use secrecy::Secret;
use sqlx::postgres::{PgArguments, PgRow};
use sqlx::{Arguments, Column, Executor, PgConnection, PgPool, Postgres, Row, Transaction, TypeInfo};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::rc::Rc;
use syn::Type;
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;
use validator::ValidateEmail;

pub fn on() -> bool {
    std::env::var_os("LIVE").is_some()
}

// ---- the program in memory, one copy per worker thread ----

struct Live {
    root: PathBuf,
    list: Vec<PathBuf>,
    prog: Rc<Prog>,
    seen: HashMap<PathBuf, Stamp>,
    broken: BTreeMap<PathBuf, String>,
}
thread_local!(static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) });

fn start() -> Live {
    let root = PathBuf::from(std::env::var("LIVE_SRC").unwrap_or_else(|_| "src".into()));
    let mut list = vec![];
    files(&root, &mut list);
    list.retain(|f| !f.ends_with("live.rs"));
    let mut p = Prog::new();
    for (m, f) in [("authentication", "validate_credentials"), ("authentication", "change_password"), ("idempotency", "try_processing"), ("idempotency", "save_response")] {
        p.native.push((m.into(), f.into()));
    }
    for f in &list {
        p.dirs.insert(module(&root, f), f.parent().unwrap().into());
    }
    Live { root, list, prog: Rc::new(p), seen: HashMap::new(), broken: BTreeMap::new() }
}

/// Picks up saved edits, then hands out the current program.
fn current() -> Result<Rc<Prog>, String> {
    LIVE.with(|l| {
        let mut l = l.borrow_mut();
        let l = l.get_or_insert_with(start);
        let dirty: Vec<(PathBuf, Stamp)> = l.list.iter().filter_map(|f| Some((f.clone(), stamp(f)?))).filter(|(f, s)| l.seen.get(f) != Some(s)).collect();
        // If requests are still running on the old code, the next one picks the edit up.
        if let (false, Some(p)) = (dirty.is_empty(), Rc::get_mut(&mut l.prog)) {
            let t = std::time::Instant::now();
            for (f, s) in dirty {
                l.seen.insert(f.clone(), s);
                match parse(&f) {
                    Ok(Some(t)) => { l.broken.remove(&f); p.load(&module(&l.root, &f), t) }
                    Ok(None) => {}
                    Err(e) => { l.broken.insert(f, e); }
                }
            }
            let c = p.finish();
            if std::env::var_os("LIVE_LOG").is_some() {
                eprintln!("[live] {} in {:.2} ms", if c.len() > 5 { format!("loaded {} functions", p.fns.len()) } else { format!("changed {c:?}") }, t.elapsed().as_secs_f64() * 1e3);
            }
        }
        match l.broken.values().next() { Some(e) => Err(e.clone()), None => Ok(l.prog.clone()) }
    })
}

// ---- one request ----

fn text(status: StatusCode, msg: String) -> HttpResponse {
    InternalError::new(msg, status).into_response()
}
trait IntoResponse { fn into_response(self) -> HttpResponse; }
impl IntoResponse for InternalError<String> {
    fn into_response(self) -> HttpResponse { actix_web::ResponseError::error_response(&self) }
}
const FAIL: StatusCode = StatusCode::INTERNAL_SERVER_ERROR;

fn form(p: &Prog, module: &str, t: &Type, pairs: Vec<(String, String)>) -> Result<V, serde::de::value::Error> {
    let id = p.resolve_ty(module, &ty_name(t)).expect("form type");
    let mut f = vec![];
    for n in &p.types[id as usize].variants[0].fields {
        match pairs.iter().find(|x| x.0 == *n) {
            Some(x) => f.push(string(x.1.clone())),
            None => return Err(serde::de::Error::custom(format!("missing field `{n}`"))),
        }
    }
    Ok(data(id, 0, f))
}

pub async fn handle(name: &'static str, req: HttpRequest, payload: web::Payload) -> HttpResponse {
    let prog = match current() { Ok(p) => p, Err(e) => return text(FAIL, format!("syntax error: {e}")) };
    let Some(&id) = prog.fnames.get(name) else { return text(FAIL, format!("no function {name}")) };
    let mut payload = payload.into_inner();
    let md = prog.fns[id as usize].module.clone();
    let ty = |n: &str| prog.resolve_ty(&md, n).unwrap();
    let mut args = vec![];
    for a in &prog.fns[id as usize].sig.inputs {
        let syn::FnArg::Typed(a) = a else { continue };
        let inner = generic(&a.ty, 0);
        args.push(match (ty_name(&a.ty).as_str(), inner.map(ty_name).as_deref()) {
            ("Form", _) => match web::Form::<Vec<(String, String)>>::from_request(&req, &mut payload).await {
                Ok(p) => match form(&prog, &md, inner.unwrap(), p.into_inner()) { Ok(v) => v, Err(e) => return actix_web::Error::from(UrlencodedError::Parse(e)).error_response() },
                Err(e) => return e.error_response(),
            },
            ("Query", _) => match web::Query::<Vec<(String, String)>>::from_query(req.query_string()) {
                Ok(p) => match form(&prog, &md, inner.unwrap(), p.into_inner()) { Ok(v) => v, Err(e) => return actix_web::Error::from(QueryPayloadError::Deserialize(e)).error_response() },
                Err(e) => return actix_web::Error::from(e).error_response(),
            },
            ("Data", Some("PgPool")) => Ext::new("pool", req.app_data::<web::Data<PgPool>>().unwrap().get_ref().clone()),
            ("Data", Some("EmailClient")) => Ext::new("email", req.app_data::<web::Data<EmailClient>>().unwrap().clone()),
            ("Data", Some("ApplicationBaseUrl")) => data(ty("ApplicationBaseUrl"), 0, vec![sstr(&req.app_data::<web::Data<ApplicationBaseUrl>>().unwrap().0)]),
            ("ReqData", Some("UserId")) => match req.extensions().get::<UserId>() { Some(u) => data(ty("UserId"), 0, vec![uuid(**u)]), None => return text(FAIL, "no user id".into()) },
            ("TypedSession", _) => data(ty("TypedSession"), 0, vec![Ext::new("session", req.get_session())]),
            ("IncomingFlashMessages", _) => match IncomingFlashMessages::from_request(&req, &mut payload).await { Ok(m) => arr(m.iter().map(|m| sstr(m.content())).collect()), Err(e) => return actix_web::Error::from(e).error_response() },
            (t, i) => return text(FAIL, format!("extractor {t}<{i:?}> is not bridged")),
        });
    }
    // The interpreter runs on its own stack. When it hits `.await` on compiled
    // code it hands us the future, we await it properly, and it carries on.
    let Ok(stack) = DefaultStack::new(16 << 20) else { return text(FAIL, "no stack".into()) };
    let mut co = Coroutine::with_stack(stack, move |y: &Yielder<V, Fut>, _: V| {
        let mut i = In::new(prog, Rc::new(Bridge { y: Cell::new(y) }));
        let r = i.call(id, args);
        respond(&mut i, r)
    });
    let mut input = V::Unit;
    loop {
        match co.resume(input) { CoroutineResult::Yield(f) => input = f.await, CoroutineResult::Return(r) => return r }
    }
}

fn respond(i: &mut In, r: R) -> HttpResponse {
    let v = match r { Ok(v) => v, Err(e) => { let m = match *e { Ctl::Panic(s) => format!("panicked: {s}"), Ctl::Unsupported(s) => format!("not supported by rustlive: {s}"), _ => "stray control flow".into() }; eprintln!("[live] {m}"); return text(FAIL, m); } };
    let (v, failed) = match &v { V::D(d) if d.tid == RESULT => (d.f.borrow()[0].clone(), d.var.get() == 1), _ => (v, false) };
    if let V::Ext(x) = &v {
        if let Some(r) = x.take::<HttpResponse>() { return r; }
        if let Some(e) = x.take::<actix_web::Error>() { return e.error_response(); }
    }
    if !failed { return text(FAIL, "handler returned something that is not a response".into()); }
    let (t, mut s) = (i.type_name(&v), String::new());
    let status = i.p.method(&t, "status_code").map(|f| i.call(f, vec![v.clone()]));
    let status = match status { Some(Ok(V::Int(s, _))) => StatusCode::from_u16(s as u16).unwrap(), _ => FAIL };
    let _ = i.show(&v, &mut s);
    text(status, s)
}

// ---- values crossing the border ----

fn uuid(u: Uuid) -> V { data(UUID, 0, vec![sstr(&u.to_string())]) }
fn first(v: &V) -> V { if let V::D(d) = v { d.f.borrow()[0].clone() } else { v.clone() } }
fn txt(v: &V) -> String { str_of(&first(v)).map(|s| s.to_string()).unwrap_or_default() }
fn uuid_of(v: &V) -> Uuid { Uuid::parse_str(&txt(v)).unwrap() }
fn fail(e: impl std::fmt::Display) -> V { err(error(e.to_string(), "Error", V::Unit)) }
fn fut(f: impl std::future::Future<Output = V> + 'static) -> Option<R> { Some(Ok(Ext::new("future", Box::pin(f) as Fut))) }

struct Query { sql: String, args: Vec<V> }
#[derive(Clone, Copy)]
enum How { Execute, One, Optional, All }

fn bind(a: &mut PgArguments, v: &V) -> Result<(), String> {
    match v {
        V::Str(_) | V::S(_) => a.add(txt(v)),
        V::Bool(b) => a.add(*b),
        V::F(f) => a.add(*f),
        V::Int(x, T::I16) => a.add(*x as i16),
        V::Int(x, T::I32 | T::Lit) => a.add(*x as i32),
        V::Int(x, _) => a.add(*x),
        V::D(d) if d.tid == UUID => a.add(uuid_of(v)),
        V::D(d) if d.tid == TIME => a.add(txt(v).parse::<DateTime<Utc>>().unwrap()),
        V::D(d) if d.tid == OPTION && d.var.get() == 1 => return bind(a, &first(v)),
        V::D(d) if d.tid == OPTION => a.add(None::<String>),
        _ => return Err("this kind of query argument is not bridged".into()),
    }.map_err(|e| e.to_string())
}

fn cell(r: &PgRow, i: usize) -> Result<Option<V>, sqlx::Error> {
    Ok(match r.column(i).type_info().name() {
        "UUID" => r.try_get::<Option<Uuid>, _>(i)?.map(uuid),
        "TEXT" | "VARCHAR" | "BPCHAR" | "NAME" => r.try_get::<Option<String>, _>(i)?.map(string),
        "INT2" => r.try_get::<Option<i16>, _>(i)?.map(|x| V::Int(x as i64, T::I16)),
        "INT4" => r.try_get::<Option<i32>, _>(i)?.map(|x| V::Int(x as i64, T::I32)),
        "INT8" => r.try_get::<Option<i64>, _>(i)?.map(|x| V::Int(x, T::I64)),
        "FLOAT8" => r.try_get::<Option<f64>, _>(i)?.map(V::F),
        "BOOL" => r.try_get::<Option<bool>, _>(i)?.map(V::Bool),
        "TIMESTAMPTZ" => r.try_get::<Option<DateTime<Utc>>, _>(i)?.map(|t| data(TIME, 0, vec![sstr(&t.to_rfc3339())])),
        t => return Err(sqlx::Error::Protocol(format!("column type {t} is not bridged"))),
    })
}

/// Column name and whether it can be NULL: what `query!` learns at compile time.
type Shape = Rc<Vec<(String, bool)>>;
thread_local!(static SHAPES: RefCell<HashMap<String, Shape>> = RefCell::new(HashMap::new()));

async fn shape(c: &mut PgConnection, sql: &str) -> Result<Shape, sqlx::Error> {
    if let Some(s) = SHAPES.with(|s| s.borrow().get(sql).cloned()) { return Ok(s); }
    let d = c.describe(sql).await?;
    let s: Shape = Rc::new(d.columns().iter().enumerate().map(|(i, c)| {
        let n = c.name();
        let base = n.split(['!', '?', ':']).next().unwrap().to_string();
        (base, if n.contains('!') { false } else if n.contains('?') { true } else { d.nullable(i).unwrap_or(true) })
    }).collect());
    SHAPES.with(|x| x.borrow_mut().insert(sql.into(), s.clone()));
    Ok(s)
}

async fn query(c: &mut PgConnection, q: Query, how: How) -> Result<V, sqlx::Error> {
    let mut a = PgArguments::default();
    for v in &q.args { bind(&mut a, v).map_err(sqlx::Error::Protocol)?; }
    if let How::Execute = how { return Ok(Ext::new("done", sqlx::query_with::<Postgres, _>(&q.sql, a).execute(c).await?.rows_affected())); }
    let sh = shape(c, &q.sql).await?;
    let rows = sqlx::query_with::<Postgres, _>(&q.sql, a).fetch_all(c).await?;
    let mut out = vec![];
    for r in &rows {
        let mut m = BTreeMap::new();
        for (i, (n, null)) in sh.iter().enumerate() {
            let v = match (cell(r, i)?, null) { (v, true) => opt(v), (Some(v), false) => v, (None, false) => return Err(sqlx::Error::Protocol(format!("unexpected NULL in {n}"))) };
            m.insert(K(sstr(n)), v);
        }
        out.push(map(m, false));
    }
    match how { How::All => Ok(arr(out)), How::Optional => Ok(opt(out.into_iter().next())), _ => out.into_iter().next().ok_or(sqlx::Error::RowNotFound) }
}
fn run(q: &Rc<Ext>, on: &V, how: How) -> Option<R> {
    let q = q.take::<Query>()?;
    let V::Ext(on) = on.clone() else { return None };
    fut(async move {
        let r = if on.kind == "pool" {
            let p = on.with(|p: &mut PgPool| p.clone()).unwrap();
            match p.acquire().await { Ok(mut c) => query(&mut c, q, how).await, Err(e) => Err(e) }
        } else {
            let mut t = on.take::<Transaction<'static, Postgres>>().expect("transaction in use");
            let r = query(&mut t, q, how).await;
            *on.v.borrow_mut() = Some(Box::new(t));
            r
        };
        match r { Ok(v) => ok(v), Err(e) => fail(e) }
    })
}

struct Bridge { y: Cell<*const Yielder<V, Fut>> }

impl Host for Bridge {
    fn wait(&self, f: Fut) -> R {
        // Valid for as long as the interpreter runs: both live on the coroutine.
        Ok(unsafe { &*self.y.get() }.suspend(f))
    }

    fn call(&self, i: &mut In, path: &str, a: &mut Vec<V>, _h: Option<&Type>) -> Option<R> {
        if let Some(s) = path.strip_prefix("HttpResponse::") {
            let c = match s { "Ok" => 200, "Created" => 201, "SeeOther" => 303, "BadRequest" => 400, "Unauthorized" => 401, "NotFound" => 404, "InternalServerError" => 500, "build" => if let V::Int(c, _) = a[0] { c as u16 } else { return None }, _ => return None };
            return Some(Ok(Ext::new("builder", HttpResponse::build(StatusCode::from_u16(c).unwrap()))));
        }
        if let Some(s) = path.strip_prefix("StatusCode::") {
            let c = match s { "OK" => 200, "CREATED" => 201, "BAD_REQUEST" => 400, "UNAUTHORIZED" => 401, "FORBIDDEN" => 403, "NOT_FOUND" => 404, "CONFLICT" => 409, "INTERNAL_SERVER_ERROR" => 500, _ => return None };
            return Some(Ok(V::Int(c, T::U16)));
        }
        Some(Ok(match path {
            "LOCATION" => sstr("location"),
            "ContentType::html" => sstr("text/html; charset=utf-8"),
            "Alphanumeric" => V::Unit,
            "error::ErrorInternalServerError" | "error::ErrorBadRequest" => {
                let mut s = String::new();
                if let Err(e) = i.show(&a[0], &mut s) { return Some(Err(e)); }
                Ext::new("error", if path.ends_with("BadRequest") { actix_web::error::ErrorBadRequest(s) } else { actix_web::error::ErrorInternalServerError(s) })
            }
            "InternalError::from_response" => a.remove(1),
            "FlashMessage::info" => Ext::new("flash", FlashMessage::info(txt(&a[0]))),
            "FlashMessage::error" => Ext::new("flash", FlashMessage::error(txt(&a[0]))),
            "Uuid::new_v4" => uuid(Uuid::new_v4()),
            "Utc::now" => data(TIME, 0, vec![sstr(&Utc::now().to_rfc3339())]),
            "thread_rng" => Ext::new("rng", ()),
            "Secret::new" | "field::display" => a.remove(0),
            "Span::current" => V::Unit,
            "anyhow!" => error(txt(&a[0]), "Error", V::Unit),
            "sqlx::query!" => { let sql = txt(&a.remove(0)); let args = a.drain(..).map(|v| i.d(v)).collect(); Ext::new("query", Query { sql, args }) }
            "authentication::password::validate_credentials" => {
                let (V::D(c), V::Ext(p)) = (&a[0], &a[1]) else { return None };
                let c = Credentials { username: txt(&c.f.borrow()[0]), password: Secret::new(txt(&c.f.borrow()[1])) };
                let p = p.with(|p: &mut PgPool| p.clone())?;
                let t = i.p.resolve_ty("authentication::password", "AuthError")?;
                return fut(async move { match authentication::validate_credentials(c, &p).await {
                    Ok(u) => ok(uuid(u)),
                    Err(e) => { let k = matches!(e, AuthError::UnexpectedError(_)) as u32; let m = match e { AuthError::InvalidCredentials(e) | AuthError::UnexpectedError(e) => e.to_string() }; err(data(t, k, vec![error(m, "Error", V::Unit)])) }
                } });
            }
            "authentication::password::change_password" => {
                let V::Ext(p) = &a[2] else { return None };
                let (u, s, p) = (uuid_of(&a[0]), Secret::new(txt(&a[1])), p.with(|p: &mut PgPool| p.clone())?);
                return fut(async move { match authentication::change_password(u, s, &p).await { Ok(()) => ok(V::Unit), Err(e) => fail(e) } });
            }
            "idempotency::persistence::try_processing" => {
                let V::Ext(p) = &a[0] else { return None };
                let (p, k, u) = (p.with(|p: &mut PgPool| p.clone())?, IdempotencyKey::try_from(txt(&a[1])).ok()?, uuid_of(&a[2]));
                let t = i.p.resolve_ty("idempotency::persistence", "NextAction")?;
                return fut(async move { match idempotency::try_processing(&p, &k, u).await {
                    Ok(NextAction::StartProcessing(x)) => ok(data(t, 0, vec![Ext::new("tx", x)])),
                    Ok(NextAction::ReturnSavedResponse(r)) => ok(data(t, 1, vec![Ext::new("response", r)])),
                    Err(e) => fail(e),
                } });
            }
            "idempotency::persistence::save_response" => {
                let (V::Ext(x), V::Ext(r)) = (&a[0], &a[3]) else { return None };
                let (x, k, u, r) = (x.take::<Transaction<'static, Postgres>>()?, IdempotencyKey::try_from(txt(&a[1])).ok()?, uuid_of(&a[2]), r.take::<HttpResponse>()?);
                return fut(async move { match idempotency::save_response(x, &k, u, r).await { Ok(r) => ok(Ext::new("response", r)), Err(e) => fail(e) } });
            }
            _ => return None,
        }))
    }

    fn method(&self, i: &mut In, r: &V, name: &str, a: &mut Vec<V>, h: Option<&Type>) -> Option<R> {
        for v in a.iter_mut() { if v.is_ptr() { *v = i.d(v.clone()); } }
        let V::Ext(x) = r else {
            return Some(Ok(match (r, name) {
                (V::D(d), "context" | "with_context") if d.tid == RESULT || d.tid == OPTION => {
                    let good = (d.tid == RESULT) == (d.var.get() == 0);
                    if good { return Some(Ok(ok(first(r)))); }
                    let m = if name == "context" { a.remove(0) } else { match i.call_v(&a[0], vec![]) { Ok(v) => v, Err(e) => return Some(Err(e)) } };
                    err(error(txt(&m), "Error", d.f.borrow().first().cloned().unwrap_or(V::Unit)))
                }
                (V::Str(_) | V::S(_), "content" | "expose_secret") => r.clone(),
                (V::Str(_) | V::S(_), "validate_email") => V::Bool(txt(r).validate_email()),
                (V::Str(_) | V::S(_), "graphemes") => it(It::Own(txt(r).graphemes(true).map(sstr).collect())),
                (V::D(_), "into_inner") => r.clone(),
                (_, "fmt") => { let V::S(b) = &a[0] else { return None }; let mut s = String::new(); if let Err(e) = i.show(r, &mut s) { return Some(Err(e)); } b.borrow_mut().push_str(&s); ok(V::Unit) }
                (V::Unit, "record") => V::Unit,
                _ => return None,
            }));
        };
        let set = |f: &mut dyn FnMut(&mut HttpResponseBuilder)| { x.with(f); r.clone() };
        Some(Ok(match (x.kind, name) {
            (_, "clone") if x.kind == "pool" => Ext::new("pool", x.with(|p: &mut PgPool| p.clone())?),
            ("pool", "begin") => { let p = x.with(|p: &mut PgPool| p.clone())?; return fut(async move { match p.begin().await { Ok(t) => ok(Ext::new("tx", t)), Err(e) => fail(e) } }); }
            ("tx", "commit") => { let t = x.take::<Transaction<'static, Postgres>>()?; return fut(async move { match t.commit().await { Ok(()) => ok(V::Unit), Err(e) => fail(e) } }); }
            ("pool" | "tx", "execute" | "fetch_one" | "fetch_optional" | "fetch_all") => { let V::Ext(q) = &a[0] else { return None }; return run(q, r, how(name)); }
            ("query", "execute" | "fetch_one" | "fetch_optional" | "fetch_all") => return run(x, &a[0], how(name)),
            ("done", "rows_affected") => V::Int(x.with(|n: &mut u64| *n)? as i64, T::U64),
            ("builder", "insert_header" | "append_header") => { let V::D(d) = &a[0] else { return None }; let (k, v) = (txt(&d.f.borrow()[0]), txt(&d.f.borrow()[1])); set(&mut |b| { if name == "insert_header" { b.insert_header((k.as_str(), v.as_str())); } else { b.append_header((k.as_str(), v.as_str())); } }) }
            ("builder", "content_type") => { let v = txt(&a[0]); set(&mut |b| { b.content_type(v.as_str()); }) }
            ("builder", "finish") => Ext::new("response", x.with(|b: &mut HttpResponseBuilder| b.finish())?),
            ("builder", "body") => { let s = txt(&a[0]); Ext::new("response", x.with(|b: &mut HttpResponseBuilder| b.body(s))?) }
            ("flash", "send") => { x.take::<FlashMessage>()?.send(); V::Unit }
            ("rng", "sample") => V::Int(rand::thread_rng().sample(Alphanumeric) as i64, T::U8),
            ("session", "renew") => { x.with(|s: &mut Session| s.renew()); V::Unit }
            ("session", "purge") => { x.with(|s: &mut Session| s.purge()); V::Unit }
            ("session", "insert") => { let (k, u) = (txt(&a[0]), uuid_of(&a[1])); match x.with(|s: &mut Session| s.insert(k, u))? { Ok(()) => ok(V::Unit), Err(e) => fail(e) } }
            ("session", "get") => {
                let want = h.and_then(|h| generic(h, 0)).and_then(|h| generic(h, 0)).map(ty_name);
                if want.as_deref() != Some("Uuid") { return Some(un("session.get of this type")); }
                let k = txt(&a[0]);
                match x.with(|s: &mut Session| s.get::<Uuid>(&k))? { Ok(u) => ok(opt(u.map(uuid))), Err(e) => fail(e) }
            }
            ("email", "send_email") => {
                let (c, to, s, html, text) = (x.with(|c: &mut web::Data<EmailClient>| c.clone())?, SubscriberEmail::parse(txt(&a[0])).ok()?, txt(&a[1]), txt(&a[2]), txt(&a[3]));
                return fut(async move { match c.send_email(&to, &s, &html, &text).await { Ok(()) => ok(V::Unit), Err(e) => fail(e) } });
            }
            _ => return None,
        }))
    }
}
fn how(n: &str) -> How { match n { "execute" => How::Execute, "fetch_one" => How::One, "fetch_optional" => How::Optional, _ => How::All } }
