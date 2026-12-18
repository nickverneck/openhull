use naval_sdk::*;
fn main() {
    std::fs::create_dir_all("output").unwrap();
    for d in [Design::monohull(), Design::catamaran(), Design::trimaran()] {
        let v = d.build(Resolution::STUDY).unwrap();
        let path = format!("output/{}", d.revision);
        std::fs::write(format!("{path}.json"), d.json().unwrap()).unwrap();
        std::fs::write(format!("{path}.obj"), v.mesh.obj()).unwrap();
        println!(
            "{path} {} faces, {:.6} m³",
            v.mesh.faces.len(),
            v.mesh.validate().unwrap()
        );
    }
}
