use nietslov::goal::{self, Answer};
#[test]
fn common_total_needs_a_connected_equality_graph() {
    let head = "Space draw a,b,c,d,e,f,g,h,j,k,l,m from [1,2,3,4,5,6,7,8,9,10,11,14];";
    let controls = [
        "let t=a+b+c; where d+e+f=t & g+h+j=t & k+l+m=t",
        "where d+e+f=a+b+c & m+l+k=g+h+j & j+h+g=d+f+e",
    ];
    let mut expected = None;
    for s in controls {
        let d = goal::discover(&format!("{head} {s}; count"), 1_000_000);
        let c = d.certificate.unwrap();
        assert!(c.verify());
        assert!(matches!(&c.answer,Answer::Count{count} if count!="0"));
        assert_eq!(expected.get_or_insert(c.answer.clone()), &c.answer);
    }
    for bad in [
        "where a+b+c=d+e+f & g+h+j=k+l+m",
        "where a+b+c=d+e+f & g+h+j=k+l+m & j+h+h=d+e+f",
        "where a+b+c=d+e+f & g+h+j=k+l+m & j+h+g>=d+e+f",
    ] {
        assert!(goal::discover(&format!("{head} {bad}; count"), 1_000_000)
            .certificate
            .is_none());
    }
}
