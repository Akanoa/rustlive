//! `sqlx::query!` and friends build unnamed types while compiling, so there is
//! nothing to wrap. This does the same job at run time: it asks Postgres which
//! columns the query returns and which of them can be NULL.
//! Copied into apps that use these macros with Postgres.
use ::rustlive::{rt::{self, Reg, Shim, ANY}, value::{*, names::*}};
use ::sqlx::{postgres::{PgArguments, PgRow}, Arguments, Column, Executor, PgConnection, PgPool, Postgres, Row, Transaction, TypeInfo};
use ::std::{cell::RefCell, collections::{BTreeMap, HashMap}, rc::Rc};

struct Query { sql: String, args: Vec<V>, shape: Shape }
#[derive(Clone)]
enum Shape { Row, Scalar, Of(String) }
#[derive(Clone, Copy, PartialEq)]
enum How { Execute, One, Optional, All }

fn is_query(v: &V) -> bool { matches!(v, V::Ext(x) if x.is::<Query>()) }

fn bind(a: &mut PgArguments, v: &V) -> Result<(), String> {
    match v {
        V::Str(_) | V::S(_) => a.add(rt::str_arg(v).unwrap().to_string()),
        V::Bool(b) => a.add(*b),
        V::F(f) => a.add(*f),
        V::Int(x, T::I16) => a.add(*x as i16),
        V::Int(x, T::I32 | T::Lit) => a.add(*x as i32),
        V::Int(x, _) => a.add(*x),
        V::A(l) => { let l = l.v.borrow(); if l.iter().all(|v| matches!(v, V::Int(_, T::U8))) { a.add(l.iter().map(|v| if let V::Int(b, _) = v { *b as u8 } else { 0 }).collect::<Vec<u8>>()) } else { return Err("lists as query arguments are not supported yet".into()) } }
        V::D(d) if d.tid == OPTION => match d.f.borrow().first() { Some(v) => return bind(a, v), None => a.add(None::<String>) },
        V::Ext(x) => {
            //uuid if let Some(u) = x.find::<::uuid::Uuid>() { return a.add(unsafe { *u }).map_err(|e| e.to_string()); }
            //chrono if let Some(t) = x.find::<::chrono::DateTime<::chrono::Utc>>() { return a.add(unsafe { *t }).map_err(|e| e.to_string()); }
            //chrono if let Some(t) = x.find::<::chrono::NaiveDate>() { return a.add(unsafe { *t }).map_err(|e| e.to_string()); }
            //json if let Some(t) = x.find::<::serde_json::Value>() { return a.add(unsafe { (*t).clone() }).map_err(|e| e.to_string()); }
            if let Some(s) = rt::str_arg(v) { a.add(s.to_string()) } else { return Err(format!("{} as a query argument is not supported yet", x.vt.rust())) }
        }
        _ => return Err("this kind of query argument is not supported yet".into()),
    }.map_err(|e| e.to_string())
}
fn cell(r: &PgRow, i: usize) -> Result<Option<V>, ::sqlx::Error> {
    Ok(match r.column(i).type_info().name() {
        "TEXT" | "VARCHAR" | "BPCHAR" | "CHAR" | "NAME" => r.try_get::<Option<String>, _>(i)?.map(|x| string(x)),
        "INT2" => r.try_get::<Option<i16>, _>(i)?.map(|x| V::Int(x as i64, T::I16)),
        "INT4" => r.try_get::<Option<i32>, _>(i)?.map(|x| V::Int(x as i64, T::I32)),
        "INT8" => r.try_get::<Option<i64>, _>(i)?.map(|x| V::Int(x, T::I64)),
        "FLOAT4" => r.try_get::<Option<f32>, _>(i)?.map(|x| V::F(x as f64)),
        "FLOAT8" => r.try_get::<Option<f64>, _>(i)?.map(V::F),
        "BOOL" => r.try_get::<Option<bool>, _>(i)?.map(V::Bool),
        "BYTEA" => r.try_get::<Option<Vec<u8>>, _>(i)?.map(|x| arr(x.into_iter().map(|b| V::Int(b as i64, T::U8)).collect())),
        //uuid "UUID" => r.try_get::<Option<::uuid::Uuid>, _>(i)?.map(|x| ::rustlive::own!(x)),
        //chrono "TIMESTAMPTZ" => r.try_get::<Option<::chrono::DateTime<::chrono::Utc>>, _>(i)?.map(|x| ::rustlive::own!(x)),
        //chrono "TIMESTAMP" => r.try_get::<Option<::chrono::NaiveDateTime>, _>(i)?.map(|x| ::rustlive::own!(x)),
        //chrono "DATE" => r.try_get::<Option<::chrono::NaiveDate>, _>(i)?.map(|x| ::rustlive::own!(x)),
        //json "JSON" | "JSONB" => r.try_get::<Option<::serde_json::Value>, _>(i)?.map(|x| ::rustlive::own!(x)),
        t => return Err(::sqlx::Error::Protocol(format!("rustlive does not read columns of type {t} yet"))),
    })
}
/// Column name, and whether it can be NULL.
type Cols = Rc<Vec<(String, bool)>>;
thread_local!(static COLS: RefCell<HashMap<String, Cols>> = RefCell::new(HashMap::new()));
async fn cols(c: &mut PgConnection, sql: &str) -> Result<Cols, ::sqlx::Error> {
    if let Some(s) = COLS.with(|s| s.borrow().get(sql).cloned()) { return Ok(s); }
    let d = c.describe(sql).await?;
    let s: Cols = Rc::new(d.columns().iter().enumerate().map(|(i, c)| { let n = c.name(); (n.split(['!', '?', ':']).next().unwrap().to_string(), if n.contains('!') { false } else if n.contains('?') { true } else { d.nullable(i).unwrap_or(true) }) }).collect());
    COLS.with(|x| x.borrow_mut().insert(sql.into(), s.clone()));
    Ok(s)
}
async fn go(c: &mut PgConnection, q: Query, how: How) -> Result<V, ::sqlx::Error> {
    let mut a = PgArguments::default();
    for v in &q.args { bind(&mut a, v).map_err(::sqlx::Error::Protocol)?; }
    if how == How::Execute { let r = ::sqlx::query_with::<Postgres, _>(&q.sql, a).execute(c).await?; return Ok(::rustlive::own!(r)); }
    let cols = cols(c, &q.sql).await?;
    let rows = ::sqlx::query_with::<Postgres, _>(&q.sql, a).fetch_all(c).await?;
    let mut out = vec![];
    for r in &rows {
        let mut f = vec![];
        for (i, (n, null)) in cols.iter().enumerate() { f.push(match (cell(r, i)?, null) { (v, true) => opt(v), (Some(v), false) => v, _ => return Err(::sqlx::Error::Protocol(format!("unexpected NULL in {n}"))) }); }
        out.push(match &q.shape {
            Shape::Scalar => f.remove(0),
            Shape::Row => rt::map_v(cols.iter().map(|c| sstr(&c.0)).zip(f).collect(), false),
            Shape::Of(t) => { let p = rt::current(); let id = rt::tid(t); let mut l = vec![]; for n in &p.types[id as usize].variants[0].fields { match cols.iter().position(|c| c.0 == *n) { Some(i) => l.push(f[i].clone()), None => return Err(::sqlx::Error::ColumnNotFound(n.clone())) } } data(id, 0, l) }
        });
    }
    match how { How::All => Ok(arr(out)), How::Optional => Ok(opt(out.into_iter().next())), _ => out.into_iter().next().ok_or(::sqlx::Error::RowNotFound) }
}
fn run(q: &V, on: &V, how: How) -> Option<V> {
    let (V::Ext(q), V::Ext(on)) = (q, on.clone()) else { return None };
    let q = q.take::<Query>()?;
    rt::fut(async move {
        // Safe to hold across `.await`: the interpreter is suspended meanwhile.
        let r = if let Some(p) = on.find::<PgPool>() { let p = unsafe { (*p).clone() }; match p.acquire().await { Ok(mut c) => go(&mut c, q, how).await, Err(e) => Err(e) } }
            else if let Some(t) = on.find::<Transaction<'static, Postgres>>() { go(unsafe { &mut **t }, q, how).await }
            else { go(unsafe { &mut *on.find::<PgConnection>()? }, q, how).await };
        Some(match r { Ok(v) => ok(v), Err(e) => err(::rustlive::own!(e)) })
    })
}
fn make(mut a: Vec<V>, shape: Shape) -> Option<V> { let sql = rt::str_arg(&a.remove(0))?.to_string(); Some(::rustlive::own!(Query { sql, args: a, shape })) }

pub fn register(r: &mut Reg) {
    r.stat(Shim { name: "sqlx::query!", args: "", ret: "", full: "", n: ANY, loose: false, fits: &[], call: |a| make(a, Shape::Row) });
    r.stat(Shim { name: "sqlx::query_scalar!", args: "", ret: "", full: "", n: ANY, loose: false, fits: &[], call: |a| make(a, Shape::Scalar) });
    r.stat(Shim { name: "sqlx::query_as!", args: "", ret: "", full: "", n: ANY, loose: false, fits: &[], call: |mut a| { let t = rt::str_arg(&a.remove(0))?.to_string(); make(a, Shape::Of(t)) } });
    macro_rules! m { ($n:literal, $h:expr) => {
        r.method(Shim { name: $n, args: "", ret: "", full: "", n: 2, loose: false, fits: &[rt::Fit::By(is_query)], call: |a| run(&a[0], &a[1], $h) });
        r.method(Shim { name: $n, args: "", ret: "", full: "", n: 2, loose: false, fits: &[rt::Fit::All, rt::Fit::By(is_query)], call: |a| run(&a[1], &a[0], $h) });
    } }
    m!("execute", How::Execute); m!("fetch_one", How::One); m!("fetch_optional", How::Optional); m!("fetch_all", How::All);
}
#[allow(dead_code)] type Unused = BTreeMap<(), ()>;
