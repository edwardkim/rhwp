use rhwp::diagnostics::ir_field_sweep::{sweep_hwp5_roundtrip,sweep_hwp5_rebuild_roundtrip,sweep_hwpx_roundtrip,tally};
use rhwp::DocumentCore;
use rhwp::diagnostics::layout_anomaly::{scan_page,AnomalyOptions};
fn main() {
    for path in std::env::args().skip(1) {
        let bytes=std::fs::read(&path).unwrap();
        let doc=DocumentCore::from_bytes(&bytes).unwrap();
        let _=doc.take_overflow_cell_lines();
        let mut cell=0u64; let mut body=0u64;
        let opts=AnomalyOptions{overflow_tolerance_px:2.0,..AnomalyOptions::default()};
        let n=doc.page_count();
        for p in 0..n {
            let tree=doc.build_page_render_tree(p).unwrap();
            cell+=u64::from(doc.take_overflow_cell_lines());
            body+=scan_page(p,&tree.root,n,&opts).overflow.iter().filter(|x|x.over_bottom>2.0).count() as u64;
        }
        println!("layout\t{path}\t{cell}\t{body}");
        let reports=if path.ends_with(".hwp") {vec![("hwp5",sweep_hwp5_roundtrip(&bytes)),("hwp5rb",sweep_hwp5_rebuild_roundtrip(&bytes))]}else{vec![("hwpx",sweep_hwpx_roundtrip(&bytes))]};
        for (lane,report) in reports {let report=report.unwrap(); for (field,count) in tally(&report){println!("ir\t{lane}\t{path}\t{field}\t{count}");}}
    }
}
