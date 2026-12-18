use super::*;
fn triangles(p: Vec<[f32; 3]>) -> Mesh {
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    m.compute_flat_normals();
    m
}
pub(super) fn rebuild(
    mut c: Commands,
    mut lab: ResMut<Lab>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    old: Query<Entity, With<Boat>>,
) {
    if !lab.dirty {
        return;
    }
    lab.dirty = false;
    for e in &old {
        c.entity(e).despawn()
    }
    let v = lab.sim.vessel();
    let eq = v.statics(1025.).solve().unwrap();
    lab.message = format!(
        "{:.0} kg   T {:.3} m   GM {:.2} m   {:.2} m³",
        v.mass.kg, eq.draft, eq.gm_t, eq.submerged.volume
    );
    let v = lab.sim.vessel();
    let d = &v.design;
    let Ok(detail) = d.build(Resolution::STUDY) else {
        return;
    };
    let hull = detail.mesh;
    let root = c
        .spawn((Boat, Transform::default(), Visibility::default()))
        .id();
    let mut paint = |rgb: u32| {
        mats.add(StandardMaterial {
            base_color: Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
            perceptual_roughness: 0.62,
            cull_mode: None,
            double_sided: true,
            ..default()
        })
    };
    let navy = paint(0x123449);
    let wood = paint(0xb67c51);
    let steel = paint(0x9eb3bd);
    let white = paint(0xf6f2dc);
    let orange = paint(0xff5b18);
    let teal = paint(0x168e92);
    let mut deck = vec![];
    let mut sides = vec![];
    for f in &hull.faces {
        let pts = f.map(|i| hull.vertices[i]);
        let bucket = if pts.iter().all(|p| p.y > 0.875) {
            &mut deck
        } else {
            &mut sides
        };
        bucket.extend(pts.map(|p| p.as_vec3().to_array()))
    }
    for (p, mat) in [(deck, wood.clone()), (sides, navy.clone())] {
        if !lab.sections && !p.is_empty() {
            c.spawn((
                Mesh3d(meshes.add(triangles(p))),
                MeshMaterial3d(mat),
                Transform::default(),
                ChildOf(root),
            ));
        }
    }
    let cube = meshes.add(Cuboid::from_length(1.));
    let block = |c: &mut Commands,
                 parent: Entity,
                 pos: Vec3,
                 size: Vec3,
                 rot: Quat,
                 mat: &Handle<StandardMaterial>| {
        c.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(pos)
                .with_scale(size)
                .with_rotation(rot),
            ChildOf(parent),
        ));
    };
    let line = |c: &mut Commands, a: Vec3, b: Vec3, w: f32, mat: &Handle<StandardMaterial>| {
        if a.distance(b) > 0.001 {
            block(
                c,
                root,
                (a + b) / 2.,
                Vec3::new(w, w, a.distance(b)),
                Quat::from_rotation_arc(Vec3::Z, (b - a).normalize()),
                mat,
            )
        }
    };
    if lab.sections {
        let point = |p: V| Vec3::from_array(p.as_vec3().to_array());
        for h in &d.hulls {
            let r = Resolution::LIVE;
            let m = h.mesh(r).unwrap();
            let count = r.bilge * 2 + 3;
            let mut previous: Option<[Vec3; 2]> = None;
            for ring in m.vertices.chunks_exact(count) {
                for i in 0..count {
                    let a = ring[i];
                    let b = ring[(i + 1) % count];
                    line(
                        &mut c,
                        point(a),
                        point(b),
                        0.014,
                        if a.y + b.y < 0. { &teal } else { &white },
                    );
                }
                let ends = [point(ring[1]), point(ring[count - 2])];
                if let Some([a, b]) = previous {
                    line(&mut c, a, ends[0], 0.025, &orange);
                    line(&mut c, b, ends[1], 0.025, &orange);
                }
                previous = Some(ends);
            }
        }
        for (p, mat) in [
            (v.mass.cg, orange),
            (eq.pose.q.inverse() * (eq.cb - eq.pose.p), teal),
        ] {
            c.spawn((
                Mesh3d(meshes.add(Sphere::new(0.07))),
                MeshMaterial3d(mat),
                Transform::from_translation(point(p)),
                ChildOf(root),
            ));
        }
        return;
    }
    let (lo, hi) = hull.bounds();
    let half = hi.x.max(-lo.x) as f32;
    if d.hulls.len() > 1 {
        block(
            &mut c,
            root,
            Vec3::new(0., 0.83, 0.55),
            Vec3::new(half * 1.65, 0.15, 7.),
            Quat::IDENTITY,
            &wood,
        )
    }
    let mast = Vec3::new(0., 0.9, -1.55);
    let top = mast + Vec3::Y * d.mast_height as f32;
    line(&mut c, mast, top, 0.14, &steel);
    for side in [-1., 1.] {
        let x = side * half * 0.8;
        line(&mut c, top, Vec3::new(x, 0.91, 0.3), 0.021, &steel);
        let mut prev = None;
        for j in -3..=3 {
            let z = j as f32 * 1.33;
            let rail = Vec3::new(x * (1. - 0.028 * z * z), 1.48, z);
            line(&mut c, rail - Vec3::Y * 0.6, rail, 0.034, &steel);
            if let Some(a) = prev {
                line(&mut c, a, rail, 0.02, &white)
            }
            prev = Some(rail);
        }
        block(
            &mut c,
            root,
            Vec3::new(side * 0.94, 1.08, 1.83),
            Vec3::new(0.36, 0.32, 2.9),
            Quat::IDENTITY,
            &white,
        );
        block(
            &mut c,
            root,
            Vec3::new(side * 0.94, 1.28, 1.83),
            Vec3::new(0.38, 0.08, 2.94),
            Quat::IDENTITY,
            &teal,
        );
    }
    line(&mut c, top, Vec3::new(0., 0.9, -5.2), 0.022, &steel);
    block(
        &mut c,
        root,
        Vec3::new(0., 1.14, -0.3),
        Vec3::new(1.65, 0.52, 2.45),
        Quat::IDENTITY,
        &white,
    );
    block(
        &mut c,
        root,
        Vec3::new(0., 1.36, -0.3),
        Vec3::new(1.69, 0.24, 2.46),
        Quat::IDENTITY,
        &navy,
    );
    block(
        &mut c,
        root,
        Vec3::new(0., 1.52, -0.3),
        Vec3::new(1.76, 0.1, 2.56),
        Quat::IDENTITY,
        &white,
    );
    let helm = Vec3::new(0., 1.97, 2.8);
    line(&mut c, helm - Vec3::Y, helm, 0.13, &steel);
    let wheel = c
        .spawn((
            Wheel,
            Transform::from_translation(helm),
            Visibility::default(),
            ChildOf(root),
        ))
        .id();
    c.spawn((
        Mesh3d(meshes.add(Torus::new(0.35, 0.4))),
        MeshMaterial3d(navy.clone()),
        Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ChildOf(wheel),
    ));
    for i in 0..3 {
        block(
            &mut c,
            wheel,
            Vec3::ZERO,
            Vec3::new(0.025, 0.74, 0.032),
            Quat::from_rotation_z(i as f32 * std::f32::consts::PI / 3.),
            &steel,
        );
    }
    block(
        &mut c,
        wheel,
        Vec3::Y * 0.37,
        Vec3::new(0.065, 0.065, 0.065),
        Quat::IDENTITY,
        &orange,
    );
    for s in &d.surfaces {
        if s.kind != Kind::Sail {
            block(
                &mut c,
                root,
                Vec3::from_array(s.pose.p.as_vec3().to_array()),
                Vec3::new(0.09, s.span as f32, (s.area / s.span) as f32),
                Quat::from_array(s.pose.q.as_quat().to_array()),
                &steel,
            );
            continue;
        }
        let boom = c
            .spawn((
                Sheet,
                Transform::from_translation(mast + Vec3::Y * 2.05),
                Visibility::default(),
                ChildOf(root),
            ))
            .id();
        let height = s.span as f32;
        let foot = (2. * s.area / s.span) as f32;
        block(
            &mut c,
            boom,
            Vec3::Z * foot * 0.5,
            Vec3::new(0.09, 0.1, foot),
            Quat::IDENTITY,
            &navy,
        );
        for j in 0..12 {
            let at = |i: usize, k: usize| {
                let u = i as f32 / 10.;
                let t = k as f32 / 12.;
                [
                    0.35 * (std::f32::consts::PI * u).sin() * (1. - t),
                    height * t + 0.055,
                    foot * u * (1. - t),
                ]
            };
            let mut p = vec![];
            for i in 0..10 {
                p.extend([at(i, j), at(i + 1, j), at(i, j + 1)]);
                if j < 11 {
                    p.extend([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)])
                }
            }
            let mat = match j {
                0 | 9 => &orange,
                1 | 10 => &navy,
                2 => &teal,
                _ => &white,
            };
            c.spawn((
                Mesh3d(meshes.add(triangles(p))),
                MeshMaterial3d(mat.clone()),
                Transform::default(),
                ChildOf(boom),
            ));
        }
    }
}
