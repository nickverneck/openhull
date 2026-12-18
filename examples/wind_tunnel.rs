use naval_sdk::*;
fn main() {
    println!("kind,alpha_deg,cl,cd0,cdi,fx,fy,fz,mx,my,mz");
    for s in Design::monohull().surfaces {
        for i in -36..=36 {
            let deg = (i * 5) as f64;
            let p = s.polar(deg.to_radians());
            let f = s.force(
                V::Z * 6.,
                if s.kind == Kind::Sail { 1.225 } else { 1025. },
                -p.alpha,
            );
            let t = s.pose.p.cross(f);
            println!(
                "{:?},{deg},{:.6},{:.6},{:.6},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4}",
                s.kind, p.cl, p.profile, p.induced, f.x, f.y, f.z, t.x, t.y, t.z
            )
        }
    }
}
