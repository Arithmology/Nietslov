use nietslov::{
    execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn exact_domains_and_composition() {
    for (q, v) in [
        ("Determine sqrt(x) given x=4", "2"),
        ("Calculate 0!+1!+2!", "4"),
        ("Compute -3!^2", "-36"),
        ("Compute (2+1)!/2!", "3"),
        ("Compute factorial(5)-choose(10,3)", "0"),
        ("Evaluate choose(4,5)+choose(0,0)", "1"),
        (r"Evaluate $\binom{7}{3}\times\sqrt{\frac{4}{25}}$", "14"),
        ("Find the square root of 0", "0"),
        ("Evaluate sqrt(49/81) + abs(-1/9)", "8/9"),
        ("Compute floor(-7/3) - ceil(-7/3)", "-1"),
        ("Evaluate gcd(0,4)+lcm(0,4)", "4"),
        ("Find mod(5!,7)", "1"),
        ("Calculate mean(choose(6,2),sqrt(25))", "10"),
        ("Let f(t)=sqrt(16)*t. Evaluate f(4!)", "96"),
        ("Determine x+y given x+y=median(4,2,9)", "4"),
        ("Sum sqrt(9)*k for k=1..4", "30"),
    ] {
        assert_eq!(json!(solved(q).answer)["value"], v, "{q}");
    }
    assert_eq!(
        json!(solved("Count x+y=choose(5,2) over nonnegative integers").answer)["count"],
        "11"
    );
    assert_eq!(
        json!(solved("Solve 3x=choose(8,3)").answer)["values"],
        json!({"x":"56/3"})
    );
}

#[test]
fn reject_undefined_ambiguous_or_unbound_operands() {
    for q in [
        "Compute sqrt(-1)",
        "Compute 0*sqrt(3)",
        "Compute sqrt(2)^2",
        "Compute factorial(-3)",
        "Evaluate 6!!",
        "Compute factorial(129)",
        "Compute choose(3,-1)",
        "Compute choose(7/3,1)",
        "Compute choose(129,2)",
        "Evaluate gcd(1/3,2)",
        "Find lcm(3,-2)",
        "Find gcd(2,3,4)",
        "Compute mod(12,0)",
        "Compute mod(-9,2)",
        "Compute floor(1/0)",
        "Compute abs(2,3)",
        "Evaluate 1/sqrt(0)",
        "Find the square root of 9 rounded up",
        "Solve x!=4",
        "Solve 3!=x",
        "Find sqrt(2^32)^0",
        "Evaluate abs((2^32)^32)",
        r"Compute $\binom{6}$",
        r"Compute $\sqrt[3]{8}$",
        "Evaluate median(0,sqrt(2),3)",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn rechecks_the_scalar_and_the_requested_conclusion() {
    let q = "Determine (x+y)^2 given x+y=choose(8,3)";
    let mut c = solved(q);
    let response = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(response["certificate"], json!(c));
    assert_eq!(response["answer"]["value"], "3136");
    assert!(c
        .lean_source()
        .unwrap()
        .contains("choose a.num.toNat b.num.toNat"));
    c.problem = q.replace("8,3", "8,2");
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_checks_definitions_and_domains_across_goals() {
    for q in [
        "Determine (x+y)^2 given x+y=choose(8,3)",
        "Compute sqrt(49/81)+abs(-5/9)",
        "Compute median(4!,mod(17,8),gcd(12,18))",
        "Count x+y=choose(5,2) over nonnegative integers",
        "Sum sqrt(4)*j for j=1..n",
        "Solve (x-sqrt(9))*(x+gcd(4,6))=0",
        "Evaluate choose(128,64)",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap(), "{q}");
    }
}
