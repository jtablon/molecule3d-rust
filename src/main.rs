mod molecules;

use macroquad::prelude::*;
use molecules::{Atom, MOLECULES, MOLECULE_COUNT, MOLECULE_NAMES};

const ATOM_COLORS: [Color; 5] = [
    Color::from_rgba(255, 255, 255, 255), // H - white
    Color::from_rgba(60, 60, 60, 255),    // C - grey
    Color::from_rgba(255, 50, 50, 255),   // O - red
    Color::from_rgba(50, 50, 255, 255),   // N - blue
    Color::from_rgba(255, 255, 50, 255),  // S - yellow
];

const ATOM_RADIUS: [f32; 5] = [3.0, 5.5, 5.0, 5.0, 6.5];
const BOND_RADIUS_BASE: f32 = 1.4;
const BOND_SEGMENTS: i32 = 12;
const WEDGE_THRESHOLD: f32 = 12.0;
const WEDGE_FACTOR: f32 = 2.4;

const BG_COLOR: Color = Color::from_rgba(30, 32, 40, 255);
const PANEL_COLOR: Color = Color::from_rgba(24, 26, 34, 255);
const GRID_COLOR: Color = Color::from_rgba(55, 58, 70, 255);
const AXES_X: Color = Color::from_rgba(200, 60, 60, 200);
const AXES_Y: Color = Color::from_rgba(60, 200, 60, 200);
const AXES_Z: Color = Color::from_rgba(60, 60, 200, 200);

const ELEMENT_SYMBOLS: [&str; 5] = ["H", "C", "O", "N", "S"];
const ELEMENT_NAMES: [&str; 5] = [
    "Hydrogène",
    "Carbone",
    "Oxygène",
    "Azote",
    "Soufre",
];

#[derive(Clone, Copy)]
struct TransformedAtom {
    atom: Atom,
    z_cam: f32,
}

#[derive(Clone, Copy)]
enum BondStyle {
    Normal,
    WedgeSolid,
    WedgeHashed,
}

fn atom_color(kind: u8) -> Color { ATOM_COLORS[kind as usize] }
fn atom_radius(kind: u8) -> f32 { ATOM_RADIUS[kind as usize] }

fn draw_atom(atom: &TransformedAtom) {
    let r = atom_radius(atom.atom.kind);
    let color = atom_color(atom.atom.kind);
    let p = vec3(atom.atom.x, atom.atom.y, atom.atom.z);
    // Sphère principale
    draw_sphere(p, r, None, color);
    // Petit reflet spéculaire pour un effet "lisse"
    let highlight = vec3(p.x + r * 0.35, p.y + r * 0.35, p.z + r * 0.35);
    draw_sphere(highlight, r * 0.25, None, Color::from_rgba(255, 255, 255, 90));
}

fn draw_bond_segment(a: &TransformedAtom, b: &TransformedAtom, style: BondStyle, bond_kind: u8) {
    let (p_back, p_front) = if a.z_cam > b.z_cam { (b, a) } else { (a, b) };
    let p1 = vec3(p_back.atom.x, p_back.atom.y, p_back.atom.z);
    let p2 = vec3(p_front.atom.x, p_front.atom.y, p_front.atom.z);
    let dir = p2 - p1;
    let len = dir.length();
    if len < 0.001 { return; }
    let direction = dir / len;

    let color = match style {
        BondStyle::WedgeHashed => Color::from_rgba(110, 110, 110, 255),
        _ => Color::from_rgba(170, 170, 170, 255),
    };

    match style {
        BondStyle::Normal => {
            let r = BOND_RADIUS_BASE * if bond_kind == 1 { 1.4 } else { 1.0 };
            for i in 0..=BOND_SEGMENTS {
                let t = (i as f32) / (BOND_SEGMENTS as f32);
                let pos = p1 + direction * (t * len);
                draw_sphere(pos, r, None, color);
            }
        }
        BondStyle::WedgeSolid => {
            let r_back = BOND_RADIUS_BASE * 0.7;
            let r_front = BOND_RADIUS_BASE * WEDGE_FACTOR;
            for i in 0..=BOND_SEGMENTS {
                let t = (i as f32) / (BOND_SEGMENTS as f32);
                let pos = p1 + direction * (t * len);
                let r = r_back + (r_front - r_back) * t;
                draw_sphere(pos, r, None, color);
            }
        }
        BondStyle::WedgeHashed => {
            let r_back = BOND_RADIUS_BASE * WEDGE_FACTOR;
            let r_front = BOND_RADIUS_BASE * 0.6;
            let segments = 9;
            for i in 0..segments {
                let t0 = (i as f32) / (segments as f32);
                let t1 = ((i as f32 + 0.55) as f32) / (segments as f32);
                if t1 > 1.0 { break; }
                let pos0 = p1 + direction * (t0 * len);
                let pos1 = p1 + direction * (t1 * len);
                let r0 = r_back + (r_front - r_back) * t0;
                let r1 = r_back + (r_front - r_back) * t1;
                for j in 0..=3 {
                    let tt = (j as f32) / (3.0);
                    let pos = pos0 + (pos1 - pos0) * tt;
                    let r = r0 + (r1 - r0) * tt;
                    draw_sphere(pos, r, None, color);
                }
            }
        }
    }
}

fn classify_bond(a: &TransformedAtom, b: &TransformedAtom) -> BondStyle {
    let dz = (a.z_cam - b.z_cam).abs();
    if dz < WEDGE_THRESHOLD { return BondStyle::Normal; }
    if a.z_cam > b.z_cam { BondStyle::WedgeSolid } else { BondStyle::WedgeHashed }
}

fn draw_grid(center: Vec3, scale: f32) {
    let size = 120.0 * scale;
    let step = 20.0 * scale;
    let y = center.y - 75.0 * scale;
    let half = size / 2.0;
    let start = -half;
    let end = half;
    for i in 0..=(size / step) as i32 {
        let v = start + (i as f32) * step;
        draw_line_3d(vec3(start + center.x, y, v + center.z), vec3(end + center.x, y, v + center.z), GRID_COLOR);
        draw_line_3d(vec3(v + center.x, y, start + center.z), vec3(v + center.x, y, end + center.z), GRID_COLOR);
    }
    let ax_len = 40.0 * scale;
    let cx = center.x + half + 10.0 * scale;
    let cy = y;
    let cz = center.z + half + 10.0 * scale;
    draw_line_3d(vec3(cx, cy, cz), vec3(cx + ax_len, cy, cz), AXES_X);
    draw_line_3d(vec3(cx, cy, cz), vec3(cx, cy + ax_len, cz), AXES_Y);
    draw_line_3d(vec3(cx, cy, cz), vec3(cx, cy, cz + ax_len), AXES_Z);
}

fn molecule_formula_counts(mol: &molecules::Molecule) -> Vec<(u8, usize)> {
    let mut counts = [0usize; 5];
    for a in mol.atoms { counts[a.kind as usize] += 1; }
    let mut parts = Vec::new();
    for kind in [1u8, 0u8, 2u8, 3u8, 4u8] {
        if counts[kind as usize] > 0 { parts.push((kind, counts[kind as usize])); }
    }
    parts
}

#[macroquad::main("Molecule 3D - Reconstruction Rust")]
async fn main() {
    request_new_screen_size(1100.0, 750.0);

    let mut mol_index: usize = 0;
    let mut scale: f32 = 0.55;
    let mut rot_y: f32 = 0.6;
    let mut rot_z: f32 = 0.35;
    let mut trans: Vec2 = vec2(0.0, 0.0);
    let mut dragging: bool = false;
    let mut last_mouse: Vec2 = vec2(0.0, 0.0);
    let mut shift_drag: bool = false;

    loop {
        let dt = get_frame_time();
        let screen_w = screen_width();
        let screen_h = screen_height();
        let panel_w = (screen_w * 0.30).max(260.0).min(360.0);
        let view_x = panel_w as i32;
        let view_w = (screen_w - panel_w) as i32;
        let view_h = screen_h as i32;

        if is_key_pressed(KeyCode::Left) && mol_index > 0 { mol_index -= 1; }
        if is_key_pressed(KeyCode::Right) && mol_index + 1 < MOLECULE_COUNT { mol_index += 1; }
        if is_key_pressed(KeyCode::Home) { mol_index = 0; }
        if is_key_pressed(KeyCode::End) { mol_index = MOLECULE_COUNT - 1; }
        if is_key_down(KeyCode::Equal) || is_key_down(KeyCode::KpAdd) { scale *= 1.0 + dt; }
        if is_key_down(KeyCode::Minus) || is_key_down(KeyCode::KpSubtract) { scale /= 1.0 + dt; }
        if is_key_pressed(KeyCode::R) { rot_y = 0.6; rot_z = 0.35; trans = vec2(0.0, 0.0); scale = 0.55; }

        let mouse = mouse_position();
        let in_3d_view = mouse.0 > panel_w;
        if is_mouse_button_pressed(MouseButton::Left) {
            dragging = true;
            last_mouse = vec2(mouse.0, mouse.1);
            shift_drag = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        }
        if is_mouse_button_released(MouseButton::Left) {
            dragging = false;
            shift_drag = false;
        }
        if dragging && in_3d_view {
            let dx = mouse.0 - last_mouse.x;
            let dy = mouse.1 - last_mouse.y;
            if shift_drag {
                trans.x += dx * 0.5;
                trans.y -= dy * 0.5;
            } else {
                rot_y += dx * 0.01;
                rot_z += dy * 0.01;
            }
            last_mouse = vec2(mouse.0, mouse.1);
        }
        let mw = mouse_wheel().1;
        if mw != 0.0 && in_3d_view {
            scale *= 1.0 + mw * 0.1;
        }

        clear_background(BG_COLOR);

        set_camera(&Camera3D {
            position: vec3(0.0, 0.0, 150.0),
            up: vec3(0.0, 1.0, 0.0),
            target: vec3(0.0, 0.0, 0.0),
            fovy: 45.0,
            projection: Projection::Perspective,
            viewport: Some((view_x, 0, view_w, view_h)),
            aspect: Some((view_w as f32) / (view_h as f32)),
            z_near: 0.1,
            z_far: 10000.0,
            render_target: None,
        });

        let mol = &MOLECULES[mol_index];

        let transformed: Vec<TransformedAtom> = mol.atoms.iter().map(|a| {
            let mut p = vec3(a.x, a.y, a.z);
            let c = rot_z.cos();
            let s = rot_z.sin();
            let x = p.x * c - p.y * s;
            let y = p.x * s + p.y * c;
            p.x = x; p.y = y;
            let c = rot_y.cos();
            let s = rot_y.sin();
            let x = p.x * c + p.z * s;
            let z = -p.x * s + p.z * c;
            p.x = x; p.z = z;
            p.y = -p.y;
            p *= scale;
            p.x += trans.x;
            p.y += trans.y;
            TransformedAtom { atom: Atom { kind: a.kind, x: p.x, y: p.y, z: p.z }, z_cam: p.z }
        }).collect();

        let mut center = vec3(trans.x, trans.y, 0.0);
        for t in &transformed { center += vec3(t.atom.x, t.atom.y, t.atom.z); }
        center /= (transformed.len().max(1) as f32);
        draw_grid(center, scale);

        #[derive(Clone, Copy)]
        enum DrawItem { Atom { idx: usize }, Bond { a1: usize, a2: usize, style: BondStyle, kind: u8 } }

        let mut items: Vec<(DrawItem, f32)> = Vec::new();
        for (i, ta) in transformed.iter().enumerate() {
            items.push((DrawItem::Atom { idx: i }, ta.z_cam));
        }
        for bond in mol.bonds {
            let i1 = bond.a1 - 1;
            let i2 = bond.a2 - 1;
            let style = classify_bond(&transformed[i1], &transformed[i2]);
            let depth = transformed[i1].z_cam.min(transformed[i2].z_cam);
            items.push((DrawItem::Bond { a1: i1, a2: i2, style, kind: bond.kind }, depth));
        }
        items.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        for (item, _depth) in items {
            match item {
                DrawItem::Atom { idx } => draw_atom(&transformed[idx]),
                DrawItem::Bond { a1, a2, style, kind } => draw_bond_segment(&transformed[a1], &transformed[a2], style, kind),
            }
        }

        set_default_camera();
        draw_rectangle(0.0, 0.0, panel_w, screen_h, PANEL_COLOR);
        let margin = 18.0;
        let mut y = 30.0;

        draw_text("Molécule", margin, y, 22.0, Color::from_rgba(200, 200, 210, 255));
        y += 28.0;
        draw_text(&format!("{} ({}/{})", MOLECULE_NAMES[mol_index], mol_index + 1, MOLECULE_COUNT), margin, y, 24.0, WHITE);
        y += 50.0;

        draw_text("Formule brute", margin, y, 20.0, Color::from_rgba(180, 180, 190, 255));
        y += 26.0;
        let formula = molecule_formula_counts(mol);
        let mut x_form = margin;
        let big_font = 56.0;
        let sub_font = 28.0;
        for (kind, count) in &formula {
            let sym = ELEMENT_SYMBOLS[*kind as usize];
            let sym_w = sym.len() as f32 * big_font * 0.55;
            draw_text(sym, x_form, y, big_font, ATOM_COLORS[*kind as usize]);
            if *count > 1 {
                draw_text(&count.to_string(), x_form + sym_w + 2.0, y + big_font * 0.45, sub_font, ATOM_COLORS[*kind as usize]);
                x_form += sym_w + sub_font * 0.6 + 8.0;
            } else {
                x_form += sym_w + 8.0;
            }
        }
        y += big_font + 20.0;

        draw_text("Composition", margin, y, 20.0, Color::from_rgba(180, 180, 190, 255));
        y += 26.0;
        for (kind, count) in &formula {
            let radius = 8.0;
            draw_circle(margin + radius, y - radius + 2.0, radius, ATOM_COLORS[*kind as usize]);
            let label = format!("{} {} : {}", ELEMENT_SYMBOLS[*kind as usize], ELEMENT_NAMES[*kind as usize], count);
            draw_text(&label, margin + 24.0, y, 18.0, Color::from_rgba(220, 220, 230, 255));
            y += 24.0;
        }

        y += 20.0;
        draw_text("Liaisons", margin, y, 20.0, Color::from_rgba(180, 180, 190, 255));
        y += 26.0;
        let bond_count = mol.bonds.len();
        let double_count = mol.bonds.iter().filter(|b| b.kind == 1).count();
        draw_text(&format!("Total : {}", bond_count), margin + 6.0, y, 18.0, Color::from_rgba(220, 220, 230, 255));
        y += 24.0;
        if double_count > 0 {
            draw_text(&format!("Dont doubles : {}", double_count), margin + 6.0, y, 18.0, Color::from_rgba(220, 220, 230, 255));
            y += 24.0;
        }

        y = screen_h - 120.0;
        draw_text("Représentation", margin, y, 18.0, Color::from_rgba(180, 180, 190, 255));
        y += 22.0;
        draw_text("Cram :", margin, y, 17.0, WHITE);
        y += 20.0;
        draw_text("wedge plein = vers toi", margin + 10.0, y, 15.0, Color::from_rgba(200, 200, 200, 255));
        y += 18.0;
        draw_text("wedge haché = loin", margin + 10.0, y, 15.0, Color::from_rgba(200, 200, 200, 255));
        y += 18.0;
        draw_text("gris = plan", margin + 10.0, y, 15.0, Color::from_rgba(200, 200, 200, 255));

        draw_text(
            "Souris (panneau droit) : glisser = rotation | Shift + glisser = translation | molette = zoom",
            panel_w + 10.0,
            screen_h - 45.0,
            16.0,
            Color::from_rgba(200, 200, 210, 255),
        );
        draw_text(
            "Clavier : ←/→ molécule | +/- zoom | R reset",
            panel_w + 10.0,
            screen_h - 22.0,
            16.0,
            Color::from_rgba(200, 200, 210, 255),
        );

        draw_line(panel_w, 0.0, panel_w, screen_h, 2.0, Color::from_rgba(60, 62, 75, 255));

        next_frame().await;
    }
}
