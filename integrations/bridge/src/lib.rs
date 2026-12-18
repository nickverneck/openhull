//! Bevy view of the same vessel used by the headless experiments.
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::PrimitiveTopology};
#[cfg(target_arch = "wasm32")]
use bevy_wxr::XrRig as Viewer;
use naval_okeanous::{OceanRef, demonstration};
use naval_sdk::{Design, Kind, Resolution, Simulation, V};
use okeanous_bevy::{Ocean, OceanPlugin, OceanUpdate};
#[cfg(not(target_arch = "wasm32"))]
#[derive(Component)]
struct Viewer;
#[derive(Component)]
struct Boat;
#[derive(Component)]
struct Sheet;
#[derive(Component)]
struct Wheel;

fn sea(o: &Ocean) -> OceanRef<'_> {
    OceanRef {
        field: &o.field,
        wind: V::X * 6.,
    }
}
fn preset(i: usize) -> Design {
    [Design::monohull, Design::catamaran, Design::trimaran][i % 3]()
}
#[derive(Resource)]
struct Lab {
    sim: Simulation,
    preset: usize,
    #[cfg(not(target_arch = "wasm32"))]
    designer: bool,
    outside: bool,
    paused: bool,
    dirty: bool,
    lag: f64,
    horizon: bool,
    anchor: Vec3,
    dt: f64,
    orbit: f32,
    sections: bool,
    message: String,
}
impl Lab {
    fn change(&mut self, d: Design, o: &Ocean) {
        match d
            .build(Resolution::LIVE)
            .and_then(|v| Simulation::new(v, &sea(o)))
        {
            Ok(sim) => {
                self.sim = sim;
                self.dirty = true;
                self.lag = 0.;
                self.message.clear()
            }
            Err(e) => self.message = format!("Rejected {e:?}"),
        }
    }
}
#[cfg(target_arch = "wasm32")]
fn number(key: &str, fallback: f64) -> f64 {
    let get = || {
        js_sys::Reflect::get(
            &js_sys::Reflect::get(&js_sys::global(), &"xrOptions".into()).ok()?,
            &key.into(),
        )
        .ok()?
        .as_string()?
        .parse::<f64>()
        .ok()
    };
    get().filter(|v| v.is_finite()).unwrap_or(fallback)
}
#[cfg(not(target_arch = "wasm32"))]
fn number(_: &str, f: f64) -> f64 {
    f
}
pub fn run(designer: bool) {
    #[cfg(target_arch = "wasm32")]
    let mut app = bevy_wxr::app(bevy_wxr::Backend::Auto);
    #[cfg(not(target_arch = "wasm32"))]
    let mut app = {
        let mut a = App::new();
        a.add_plugins(DefaultPlugins);
        a
    };
    let o = Ocean {
        field: demonstration(if designer {
            0.
        } else {
            number("waves", 1.).clamp(0., 2.)
        })
        .unwrap(),
        cells: number("cells", 144.).clamp(32., 384.) as u32,
        seconds: 0.,
        diagnostic: 0,
    };
    let id = number("preset", 0.).clamp(0., 2.) as usize;
    let sim = Simulation::new(preset(id).build(Resolution::LIVE).unwrap(), &sea(&o)).unwrap();
    app.insert_resource(Lab {
        sim,
        preset: id,
        #[cfg(not(target_arch = "wasm32"))]
        designer,
        outside: designer,
        paused: designer,
        dirty: true,
        lag: 0.,
        anchor: Vec3::ZERO,
        dt: 1. / number("physics", 100.).clamp(50., 200.),
        horizon: number("horizon", 1.) != 0.,
        orbit: -0.96,
        sections: false,
        message: String::new(),
    })
    .insert_resource(o)
    .add_plugins(OceanPlugin)
    .add_systems(Startup, light)
    .add_systems(
        Update,
        (input, rebuild, motion, view).chain().before(OceanUpdate),
    )
    .run();
}
fn light(mut c: Commands) {
    #[cfg(not(target_arch = "wasm32"))]
    c.spawn((
        Viewer,
        Camera3d::default(),
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        bevy::core_pipeline::tonemapping::DebandDither::Disabled,
    ));
    c.spawn((
        DirectionalLight {
            illuminance: 3400.,
            ..default()
        },
        Transform::from_xyz(-4., 7., 3.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
#[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
fn input(
    mut lab: ResMut<Lab>,
    o: Res<Ocean>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    #[cfg(target_arch = "wasm32")] tracking: Res<bevy_wxr::Tracking>,
    #[cfg(target_arch = "wasm32")] mut events: MessageReader<bevy_wxr::SelectChanged>,
) {
    use KeyCode::*;
    let l = &mut *lab;
    let axis = |a, b| (keys.pressed(a) as i32 - keys.pressed(b) as i32) as f64;
    let mut change = keys.just_pressed(KeyC);
    let mut reset = keys.just_pressed(KeyR);
    let mut switch = keys.just_pressed(KeyV);
    let mut sheet = axis(ArrowUp, ArrowDown);
    let mut helm = axis(ArrowRight, ArrowLeft) * 0.45;
    #[cfg(target_arch = "wasm32")]
    {
        use bevy_wxr::wxr::Handedness::*;
        use js_sys::Reflect;
        if let Ok(input) = Reflect::get(&js_sys::global(), &"helmInput".into()) {
            let take = |key: &str| {
                let k = key.into();
                let v = Reflect::get(&input, &k).unwrap_or_default();
                let _ = Reflect::set(&input, &k, &wasm_bindgen::JsValue::UNDEFINED);
                v
            };
            reset |= take("reset").as_bool().unwrap_or(false);
            switch |= take("view").as_bool().unwrap_or(false);
            if let Some(a) = take("sheet").as_f64() {
                l.sim.controls.trim = a.to_radians()
            }
            helm = Reflect::get(&input, &"helm".into())
                .ok()
                .and_then(|a| a.as_f64())
                .unwrap_or(0.)
                .to_radians();
        }
        for e in events.read().filter(|e| e.1) {
            change |= e.0 == Left;
            reset |= e.0 == Right
        }
        if tracking.immersive {
            l.outside = false;
            switch = false;
            if reset && let Some(head) = tracking.head {
                l.anchor = Vec3::new(head.position.x, 0., head.position.z);
            }
            helm = 0.;
            for i in tracking.inputs.iter().filter(|i| i.tracked) {
                let stick = i.axes.thumbstick;
                if i.handedness == Left && stick.y.abs() > 0.08 {
                    sheet = stick.y as f64
                }
                if i.handedness == Right && stick.x.abs() > 0.08 {
                    helm = stick.x as f64 * 0.5
                }
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    if !tracking.immersive {
        l.anchor = Vec3::ZERO;
    }
    if switch {
        l.outside = !l.outside
    }
    if keys.just_pressed(Space) {
        l.paused = !l.paused
    }
    if keys.just_pressed(KeyH) {
        l.horizon = !l.horizon
    }
    l.orbit += axis(KeyD, KeyA) as f32 * time.delta_secs();
    if change {
        l.preset = (l.preset + 1) % 3;
        l.change(preset(l.preset), &o)
    }
    if reset && !change {
        l.change(l.sim.vessel().design.clone(), &o)
    }
    l.sim.controls.rudder = helm;
    l.sim.controls.trim = (l.sim.controls.trim + sheet * time.delta_secs_f64()).clamp(-1.5, 1.5);
    #[cfg(not(target_arch = "wasm32"))]
    if l.designer {
        if keys.just_pressed(KeyW) {
            l.sections = !l.sections;
            l.outside = true;
            l.dirty = true;
        }
        edit(l, &keys, &o)
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn edit(l: &mut Lab, keys: &ButtonInput<KeyCode>, o: &Ocean) {
    use KeyCode::*;
    let mut d = l.sim.vessel().design.clone();
    let delta = |a, b| (keys.just_pressed(a) as i32 - keys.just_pressed(b) as i32) as f64;
    let (b, x, y, a, k) = (
        delta(KeyB, KeyN),
        delta(Equal, Minus),
        delta(KeyU, KeyJ),
        delta(KeyT, KeyG),
        delta(KeyK, KeyM),
    );
    if [b, x, y, a, k].iter().any(|&v| v != 0.) {
        for h in &mut d.hulls {
            h.pose.p.x *= 1. + 0.05 * x;
            for s in &mut h.stations {
                s.half *= 1. + 0.05 * b
            }
        }
        for load in &mut d.loads {
            if load.name == "ballast" {
                load.pose.p.y += 0.1 * y
            }
        }
        for s in &mut d.surfaces {
            s.area *= 1. + 0.05 * if s.kind == Kind::Sail { a } else { k }
        }
        l.change(d, o);
    }
    if keys.just_pressed(KeyS) {
        let d = &l.sim.vessel().design;
        let save = || -> std::io::Result<()> {
            std::fs::create_dir_all("output")?;
            std::fs::write("output/design.json", d.json()?)?;
            std::fs::write(
                "output/design.obj",
                d.build(Resolution::STUDY)
                    .map_err(|_| std::io::ErrorKind::InvalidData)?
                    .mesh
                    .obj(),
            )
        };
        l.message = format!("Save {:?}", save());
    }
    if keys.just_pressed(KeyL) {
        match std::fs::read_to_string("output/design.json")
            .ok()
            .and_then(|s| Design::parse(&s).ok())
        {
            Some(d) => l.change(d, o),
            None => l.message = "Load failed".into(),
        }
    }
}
fn motion(
    mut lab: ResMut<Lab>,
    mut o: ResMut<Ocean>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let l = &mut *lab;
    let dt = l.dt;
    if !l.paused {
        l.lag += time.delta_secs_f64().min(0.08)
    } else if keys.just_pressed(KeyCode::KeyP) {
        l.lag += dt
    }
    while l.lag >= dt {
        if let Err(e) = l.sim.step(&sea(&o), dt) {
            l.message = format!("{e:?}");
            l.paused = true;
            l.lag = 0.;
            break;
        }
        l.lag -= dt;
    }
    o.seconds = l.sim.state.seconds;
}
fn view(
    l: Res<Lab>,
    mut parts: Query<
        (
            &mut Transform,
            Has<Boat>,
            Has<Viewer>,
            Has<Sheet>,
            Has<Wheel>,
        ),
        Or<(With<Boat>, With<Viewer>, With<Sheet>, With<Wheel>)>,
    >,
    #[cfg(not(target_arch = "wasm32"))] mut windows: Query<&mut Window>,
) {
    let sim = &l.sim;
    let s = sim.state;
    let v = sim.vessel();
    let p = s.pose(v.mass);
    let q = Quat::from_array(p.q.as_quat().to_array());
    let center = Vec3::from_array(p.p.as_vec3().to_array())
        + if l.sections { Vec3::Y * 2. } else { Vec3::ZERO };
    for (mut t, boat, viewer, sheet, wheel) in &mut parts {
        if boat {
            t.rotation = q;
            t.translation = center
        }
        if viewer {
            if l.outside {
                *t = Transform::from_translation(
                    center
                        + Quat::from_rotation_y(l.orbit)
                            * if l.sections {
                                Vec3::new(0., 3., 10.)
                            } else {
                                Vec3::new(0., 8., 20.)
                            },
                )
                .looking_at(
                    center + Vec3::Y * if l.sections { 0. } else { 5.9 },
                    Vec3::Y,
                )
            } else {
                t.translation = center + q * Vec3::new(0., 0.92, 3.65);
                t.rotation = if l.horizon {
                    Quat::from_rotation_y(q.to_euler(EulerRot::YXZ).0)
                } else {
                    q
                };
                let offset = t.rotation * l.anchor;
                t.translation -= offset;
            }
        }
        if sheet {
            t.rotation = Quat::from_rotation_y(sim.controls.trim as f32)
        }
        if wheel {
            t.rotation = Quat::from_rotation_z(-sim.controls.rudder as f32 * 3.)
        }
    }
    let (yaw, pitch, roll) = q.to_euler(EulerRot::YXZ);
    let label = format!(
        "{}   {:.1} s   {:.2} m/s   roll {:+.1}°   pitch {:+.1}°   heading {:+.0}°   sheet {:.0}°   rudder {:+.0}°   {}",
        v.design.revision,
        s.seconds,
        s.velocity.length(),
        roll.to_degrees(),
        pitch.to_degrees(),
        -yaw.to_degrees(),
        sim.controls.trim.to_degrees(),
        sim.controls.rudder.to_degrees(),
        l.message
    );
    #[cfg(target_arch = "wasm32")]
    let _ = js_sys::Reflect::set(&js_sys::global(), &"boat".into(), &label.into());
    #[cfg(not(target_arch = "wasm32"))]
    for mut window in &mut windows {
        window.title = label.clone()
    }
}
mod model;
use model::rebuild;
