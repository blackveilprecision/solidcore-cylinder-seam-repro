use solidcore_ops::{Body, CheckLevel};
use solidcore_step::{p21, topology};

fn main() {
    let path = std::env::args().nth(1).expect("a STEP file");
    let ex = p21::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let solids = topology::read_solids(&ex);
    assert!(solids.failures.is_empty(), "{:?}", solids.failures);
    let brep = &solids.solids[0].brep;
    brep.validate().unwrap();
    let (body, _) = Body::from_record(brep, false).unwrap();
    let report = body.check(CheckLevel::Geometry).unwrap();
    println!("valid={} failures={}\n{}", report.is_valid(), report.failures, report.text);
}
