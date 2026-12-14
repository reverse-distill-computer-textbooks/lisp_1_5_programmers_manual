//! Small S-expression evaluator, not a historical interpreter.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Value {
    Atom(&'static str),
    Pair(Box<Value>, Box<Value>),
}
const NIL: Value = Value::Atom("NIL");
const T: Value = Value::Atom("T");
fn pair(a: Value, b: Value) -> Value {
    Value::Pair(Box::new(a), Box::new(b))
}

enum Expr {
    Quote(Value),
    Cons(Box<Expr>, Box<Expr>),
    Car(Box<Expr>),
    Cdr(Box<Expr>),
    Atom(Box<Expr>),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
}
use Expr::*;
fn q(v: Value) -> Box<Expr> { Box::new(Quote(v)) }

fn ev(e: &Expr) -> Result<Value, &'static str> {
    match e {
        Quote(x) => Ok(x.clone()),
        Cond(t,y,n) => if ev(t)? == NIL { ev(n) } else { ev(y) },
        Cons(a,b) => Ok(pair(ev(a)?,ev(b)?)),
        Atom(x) => Ok(match ev(x)? { Value::Atom(_) => T, Value::Pair(_,_) => NIL }),
        Car(x) => match ev(x)? {
            Value::Pair(a,_) => Ok(*a),
            _ => Err("CAR needs a pair"),
        },
        Cdr(x) => match ev(x)? {
            Value::Pair(_,b) => Ok(*b),
            _ => Err("CDR needs a pair"),
        },
    }
}

fn values(atoms: &[Value], children: &[Value]) -> Vec<Value> {
    let mut out = atoms.to_vec();
    for a in children { for b in children { out.push(pair(a.clone(),b.clone())); }}
    out
}
fn check() -> (usize,usize) {
    let atoms = [NIL, Value::Atom("BLUE")];
    let data = values(&atoms, &values(&atoms,&atoms));
    let mut count = 0;
    for a in &data { for b in &data {
        let build = || Box::new(Cons(q(a.clone()),q(b.clone())));
        assert_eq!(ev(&Car(build())), Ok(a.clone()));
        assert_eq!(ev(&Cdr(build())), Ok(b.clone()));
        assert_eq!(ev(&Atom(build())), Ok(NIL));
        count += 1;
    }}
    let dead = || Box::new(Car(q(Value::Atom("BLUE"))));
    for a in &data {
        let ok = q(Value::Atom("OK"));
        let (yes,no) = if a == &NIL {(dead(),ok)} else {(ok,dead())};
        assert_eq!(ev(&Cond(q(a.clone()),yes,no)),Ok(Value::Atom("OK")));
        assert_eq!(ev(&Atom(q(a.clone()))),Ok(if matches!(a, Value::Atom(_)) {T} else {NIL}));
    }
    assert!(ev(&dead()).is_err());
    (count,data.len())
}
fn atom_name(v: Value) -> &'static str {
    match v {Value::Atom(s)=>s, _=>panic!("expected demo atom")}
}
fn main() {
    let (pairs,tests)=check();
    println!("constructed pair fixtures: {pairs}; guarded branch fixtures: {tests}");
    let tail=Cdr(q(pair(Value::Atom("BLUE"),Value::Atom("GREEN"))));
    println!("quoted pair cdr: {}",atom_name(ev(&tail).unwrap()));
    let lazy=Cond(q(NIL),Box::new(Car(q(NIL))),q(Value::Atom("OK")));
    println!("lazy branch: {}",atom_name(ev(&lazy).unwrap()));
}

#[test]
fn generated_projection_and_guard_checks() { assert_eq!(check(),(1444,38)); }
