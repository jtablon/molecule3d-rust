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

// ---------------------------------------------------------------------------
//  Géométrie moléculaire : angles et plan de représentation
// ---------------------------------------------------------------------------

fn atom_pos(mol: &molecules::Molecule, idx0: usize) -> Vec3 {
    let a = &mol.atoms[idx0];
    vec3(a.x, a.y, a.z)
}

/// Vecteurs voisins (indices 0-based) de l'atome `center`.
fn neighbors(mol: &molecules::Molecule, center: usize) -> Vec<usize> {
    let mut v = Vec::new();
    for b in mol.bonds {
        let i1 = b.a1 - 1;
        let i2 = b.a2 - 1;
        if i1 == center { v.push(i2); }
        if i2 == center { v.push(i1); }
    }
    v
}

/// Moment d'inertie (kg·m²) autour d'un axe passant par le centre de masse.
/// Somme en uma·pm² (valeurs ~1e4, sûres en f32) puis conversion unique,
/// pour éviter tout sous-dépassement.
fn principal_inertia(mol: &molecules::Molecule, axis: Vec3) -> f32 {
    let mut total = 0.0f32;
    let mut c = Vec3::ZERO;
    for a in mol.atoms {
        let m = ATOMIC_MASS[a.kind as usize];
        c += vec3(a.x, a.y, a.z) * m;
        total += m;
    }
    if total <= 0.0 { return 0.0; }
    c /= total;

    let axis = axis.normalize_or_zero();
    let mut i_pm2_uma = 0.0f32;
    for a in mol.atoms {
        let m = ATOMIC_MASS[a.kind as usize];
        let r = vec3(a.x, a.y, a.z) - c;
        let perp = r - axis * r.dot(axis);
        i_pm2_uma += m * perp.length_squared();
    }
    // 1 uma.pm^2 = 1.66054e-27 kg x (1e-12 m)^2 = 1.66054e-51 kg.m^2
    // On garde le resultat en 1e-47 kg.m^2 (unite usuelle des molecules)
    i_pm2_uma * 1.660_539_066_60e-4
}

/// Constante rotationnelle B = h / (8 pi^2 I), exprimee en cm-1.
/// `inertia` est fourni en unite de 1e-47 kg.m^2.
fn rotational_constant(inertia_1e47: f32) -> f32 {
    let h = 6.626_070_15e-34f64;
    let c_cm = 2.997_924_58e10f64;
    let pi = std::f64::consts::PI;
    if inertia_1e47 <= 0.0 { return 0.0; }
    let inertia = inertia_1e47 as f64 * 1e-47;
    let b = h / (8.0 * pi * pi * inertia * c_cm);
    b as f32
}

/// Normale du plan moyen passant par le centroïde (moindres carrés).
/// Retourne (centroide, normale unitaire).
/// La normale est le vecteur propre associé à la plus petite valeur propre
/// de la matrice de covariance (obtenu par itérations inverses déflatées).
fn molecule_plane(mol: &molecules::Molecule) -> (Vec3, Vec3) {
    let n = mol.atoms.len().max(1) as f32;
    let mut c = Vec3::ZERO;
    for a in mol.atoms { c += vec3(a.x, a.y, a.z); }
    c /= n;

    let mut cov = [[0.0f32; 3]; 3];
    for a in mol.atoms {
        let d = vec3(a.x, a.y, a.z) - c;
        let dv = [d.x, d.y, d.z];
        for i in 0..3 {
            for j in 0..3 { cov[i][j] += dv[i] * dv[j]; }
        }
    }
    for i in 0..3 { cov[i][i] += 1e-3; } // régularisation

    // Matrice d'itération inverse (matrice adjointe / déterminant)
    let (a, b, cc) = (cov[0][0], cov[0][1], cov[0][2]);
    let (d, e, f) = (cov[1][0], cov[1][1], cov[1][2]);
    let (g, h, k) = (cov[2][0], cov[2][1], cov[2][2]);
    let det = a * (e * k - f * h) - b * (d * k - f * g) + cc * (d * h - e * g);
    let inv = if det.abs() < 1e-9 {
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
    } else {
        let id = 1.0 / det;
        [
            [(e * k - f * h) * id, (cc * h - b * k) * id, (b * f - cc * e) * id],
            [(f * g - d * k) * id, (a * k - cc * g) * id, (cc * d - a * f) * id],
            [(d * h - e * g) * id, (b * g - a * h) * id, (a * e - b * d) * id],
        ]
    };

    // Itérations inverses avec déflation : d'abord le plus petit vecteur
    // propre, puis on retire cette direction pour trouver le suivant
    // (utilisé pour l'axe principal dans is_linear_molecule).
    let mut v = vec3(0.31, 0.47, 0.83).normalize();
    for _ in 0..64 {
        let vv = [v.x, v.y, v.z];
        let mut m = [0.0f32; 3];
        for i in 0..3 {
            for j in 0..3 { m[i] += inv[i][j] * vv[j]; }
        }
        let nv = vec3(m[0], m[1], m[2]);
        if nv.length() < 1e-12 { break; }
        v = nv.normalize();
    }
    (c, v.normalize_or_zero())
}

/// Angle en degrés entre deux liaisons partant du même atome.
fn angle_between(mol: &molecules::Molecule, center: usize, a: usize, b: usize) -> Option<f32> {
    let c = atom_pos(mol, center);
    let va = atom_pos(mol, a) - c;
    let vb = atom_pos(mol, b) - c;
    if va.length() < 1e-6 || vb.length() < 1e-6 { return None; }
    let cosang = (va.dot(vb) / (va.length() * vb.length())).clamp(-1.0, 1.0);
    Some(cosang.acos().to_degrees())
}

/// Angle (degrés) entre le plan de la molécule (référentiel) et le plan
/// de représentation vu par la caméra, après rotation utilisateur.
fn plane_vs_screen_angle(base_normal: Vec3, rot_y: f32, rot_z: f32) -> f32 {
    // Applique les mêmes rotations que le rendu sur la normale du plan
    let mut p = base_normal;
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
    // Normale de l'écran = (0,0,1) ; angle entre plans = angle entre normales
    let n_screen = vec3(0.0, 0.0, 1.0);
    let cosang = (p.dot(n_screen) / p.length().max(1e-6)).clamp(-1.0, 1.0);
    cosang.acos().to_degrees()
}

/// Liste des angles "remarquables" de la molécule (couples de liaisons
/// autour d'un même centre). Limite aux centres ayant >= 2 voisins.
fn bond_angles(mol: &molecules::Molecule) -> Vec<(usize, usize, usize, f32)> {
    let mut out = Vec::new();
    for center in 0..mol.atoms.len() {
        let nb = neighbors(mol, center);
        for i in 0..nb.len() {
            for j in (i + 1)..nb.len() {
                if let Some(ang) = angle_between(mol, center, nb[i], nb[j]) {
                    out.push((center, nb[i], nb[j], ang));
                }
            }
        }
    }
    out
}

fn bond_length(mol: &molecules::Molecule, a: usize, b: usize) -> f32 {
    (atom_pos(mol, a) - atom_pos(mol, b)).length()
}

// ---------------------------------------------------------------------------
//  Spectroscopie : modes de vibration, fréquences, longueurs d'onde
// ---------------------------------------------------------------------------

/// Modes internes d'une molécule = 3N - 6 (linéaire : 3N - 5).
fn vibration_mode_count(n_atoms: usize, linear: bool) -> usize {
    let n = n_atoms as i32;
    let total = if linear { 3 * n - 5 } else { 3 * n - 6 };
    total.max(0) as usize
}

/// Mode de vibration "générique" : nom court + type d'animation.
#[derive(Clone, Copy)]
enum VibKind {
    Stretch,       // élongation d'une liaison
    Bend,          // déformation angulaire
    SymStretch,    // élongation symétrique de toutes les liaisons X-H
    AsymStretch,   // élongation asymétrique
    Rock,
    Wag,
    Twist,
    OutOfPlane,
}

struct VibMode {
    label: &'static str,
    kind: VibKind,
    /// amplitude d'animation
    amp: f32,
    /// "displacement unit" appliqué aux atomes concernés
    atoms: Vec<usize>,
}

/// Construit une liste raisonnable de modes pour la molécule courante.
/// Ce n'est pas la matrice GF complète, mais une décomposition pédagogique
/// qui respecte le comptage 3N-6 (ou 3N-5).
fn build_modes(mol: &molecules::Molecule, n_modes: usize) -> Vec<VibMode> {
    let mut modes = Vec::new();
    let centers: Vec<usize> = (0..mol.atoms.len())
        .filter(|&c| neighbors(mol, c).len() >= 2)
        .collect();

    // 1) Élongations symétriques et asymétriques par centre
    for &c in &centers {
        let nb = neighbors(mol, c);
        if nb.len() >= 2 {
            modes.push(VibMode { label: "v-s : elongation symetrique", kind: VibKind::SymStretch, amp: 1.0, atoms: nb.clone() });
            modes.push(VibMode { label: "v-a : elongation asymetrique", kind: VibKind::AsymStretch, amp: 1.0, atoms: nb.clone() });
        }
    }

    // 2) Déformations angulaires (bend) par couple de voisins
    for &c in &centers {
        let nb = neighbors(mol, c);
        for i in 0..nb.len() {
            for j in (i + 1)..nb.len() {
                modes.push(VibMode { label: "delta : deformation angulaire", kind: VibKind::Bend, amp: 1.0, atoms: vec![c, nb[i], nb[j]] });
            }
        }
    }

    // 3) Modes de torsion / balancement pour les molécules non planes
    if mol.atoms.len() >= 4 {
        modes.push(VibMode { label: "rho : rocking (balancement)", kind: VibKind::Rock, amp: 1.0, atoms: centers.first().map(|&c| neighbors(mol, c)).unwrap_or_default() });
        modes.push(VibMode { label: "omega : wagging (battement)", kind: VibKind::Wag, amp: 1.0, atoms: centers.first().map(|&c| neighbors(mol, c)).unwrap_or_default() });
        modes.push(VibMode { label: "tau : twisting (torsion)", kind: VibKind::Twist, amp: 1.0, atoms: centers.first().map(|&c| neighbors(mol, c)).unwrap_or_default() });
        modes.push(VibMode { label: "gamma : hors du plan", kind: VibKind::OutOfPlane, amp: 1.0, atoms: centers.first().map(|&c| neighbors(mol, c)).unwrap_or_default() });
    }

    // 4) Élongations individuelles pour compléter jusqu'à n_modes
    for b in mol.bonds {
        if modes.len() >= n_modes { break; }
        modes.push(VibMode { label: "v : elongation liaison", kind: VibKind::Stretch, amp: 1.0, atoms: vec![b.a1 - 1, b.a2 - 1] });
    }

    modes.truncate(n_modes.max(1));
    if modes.is_empty() {
        modes.push(VibMode { label: "v : elongation", kind: VibKind::Stretch, amp: 1.0, atoms: vec![0] });
    }
    modes
}

/// Décalage de phase déterministe propre à un mode (0..1).
fn mode_anim_seed(mode: &VibMode) -> f32 {
    let mut h = 0u32;
    for b in mode.label.as_bytes() { h = h.wrapping_mul(31).wrapping_add(*b as u32); }
    (h % 1000) as f32 / 1000.0
}

/// Déplacement des atomes pour un mode, à l'instant t (phase).
fn mode_displacement(mol: &molecules::Molecule, mode: &VibMode, t: f32) -> Vec<Vec3> {
    let mut disp = vec![Vec3::ZERO; mol.atoms.len()];
    let s = (t * 2.0 * std::f32::consts::PI).sin();
    match mode.kind {
        VibKind::SymStretch => {
            if let Some(&c) = mode.atoms.first() {
                // retrouve le centre : on suppose que le premier atome listé est un voisin,
                // le centre est celui qui est connecté à tous. Approximation : centroïde.
                let mut ctr = Vec3::ZERO;
                for &a in &mode.atoms { ctr += atom_pos(mol, a); }
                ctr /= mode.atoms.len() as f32;
                let _ = c;
                for &a in &mode.atoms {
                    let d = (atom_pos(mol, a) - ctr).normalize_or_zero();
                    disp[a] = d * (0.6 * mode.amp * s * 18.0);
                }
            }
        }
        VibKind::AsymStretch => {
            for (k, &a) in mode.atoms.iter().enumerate() {
                let mut ctr = Vec3::ZERO;
                for &b in &mode.atoms { ctr += atom_pos(mol, b); }
                ctr /= mode.atoms.len() as f32;
                let d = (atom_pos(mol, a) - ctr).normalize_or_zero();
                let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
                disp[a] = d * (0.6 * mode.amp * sign * s * 18.0);
            }
        }
        VibKind::Bend => {
            if mode.atoms.len() == 3 {
                let c = mode.atoms[0];
                let a = mode.atoms[1];
                let b = mode.atoms[2];
                let pc = atom_pos(mol, c);
                let pa = atom_pos(mol, a);
                let pb = atom_pos(mol, b);
                let ua = (pa - pc).normalize_or_zero();
                let ub = (pb - pc).normalize_or_zero();
                let perp = (ua + ub).normalize_or_zero();
                disp[a] = perp * (0.5 * mode.amp * s * 14.0) + ua * (0.25 * mode.amp * s * 10.0);
                disp[b] = perp * (0.5 * mode.amp * s * 14.0) + ub * (0.25 * mode.amp * s * 10.0);
            }
        }
        VibKind::Stretch => {
            if mode.atoms.len() >= 2 {
                let a = mode.atoms[0];
                let b = mode.atoms[1];
                let d = (atom_pos(mol, a) - atom_pos(mol, b)).normalize_or_zero();
                disp[a] = d * (mode.amp * s * 16.0);
                disp[b] = -d * (mode.amp * s * 16.0);
            }
        }
        VibKind::Rock | VibKind::Wag | VibKind::Twist | VibKind::OutOfPlane => {
            // Rotation/pivotement collectif des voisins d'un centre
            let (centroid, normal) = molecule_plane(mol);
            let axis = if mode.kind as u8 == VibKind::Wag as u8 { normal } else { Vec3::Y };
            for &a in &mode.atoms {
                let r = atom_pos(mol, a) - centroid;
                let cross = axis.cross(r);
                let mag = match mode.kind {
                    VibKind::Rock => 0.35,
                    VibKind::Wag => 0.55,
                    VibKind::Twist => 0.70,
                    _ => 0.85,
                };
                disp[a] = cross * (mag * mode.amp * s * 0.12);
            }
        }
    }

    // Recentre : on retire la translation de centre de masse (les modes
    // internes ne déplacent pas le centre de masse) et on renormalise
    // pour que l'amplitude visuelle soit constante d'un mode à l'autre.
    let mut mtot = 0.0f32;
    let mut drift = Vec3::ZERO;
    for (i, a) in mol.atoms.iter().enumerate() {
        let m = ATOMIC_MASS[a.kind as usize];
        mtot += m;
        drift += disp[i] * m;
    }
    if mtot > 0.0 {
        drift /= mtot;
        for d in disp.iter_mut() { *d -= drift; }
    }
    let mut maxd = 0.0f32;
    for d in &disp { maxd = maxd.max(d.length()); }
    if maxd > 1e-6 {
        // amplitude cible ~14 pm (bien visible mais pas caricaturale)
        let k = 14.0 / maxd;
        for d in disp.iter_mut() { *d *= k; }
    }
    disp
}

/// Fréquence d'animation propre à chaque mode (Hz) : les modes de plus
/// haute fréquence vibrent visiblement plus vite a l'ecran.
fn mode_anim_freq(mode: &VibMode) -> f32 {
    match mode.kind {
        VibKind::SymStretch | VibKind::AsymStretch | VibKind::Stretch => 0.45,
        VibKind::Bend => 0.32,
        VibKind::Rock => 0.26,
        VibKind::Wag => 0.22,
        VibKind::Twist => 0.18,
        VibKind::OutOfPlane => 0.15,
    }
}

/// Phase propre à un mode (decalage pour ne pas synchroniser toutes les vues).
fn mode_phase(mode: &VibMode, t: f32) -> f32 {
    (t * mode_anim_freq(mode) * 2.0 * std::f32::consts::PI).sin()
}

/// Approximation de la fréquence d'élongation par la loi de Hooke :
///   ν̃ = (1/2πc)·sqrt(k/μ)
/// Retourne un nombre d'onde en cm⁻¹.
fn hooke_wavenumber(k_nm: f32, mu_amu: f32) -> f32 {
    // k en N/m = 1e-9 N/nm ; μ en uma = 1.66054e-27 kg
    // ν̃(cm⁻¹) = (1/(2πc))·sqrt(k/μ) avec c = 2.99792458e10 cm/s
    let k = k_nm * 1.0; // N/m
    let mu = (mu_amu * 1.660_539_066_60e-27).max(1e-30);
    let nu_hz = (1.0 / (2.0 * std::f32::consts::PI)) * (k / mu).sqrt();
    nu_hz / 2.997_924_58e10
}

fn reduce_mass(a: f32, b: f32) -> f32 { a * b / (a + b) }

const ATOMIC_MASS: [f32; 5] = [1.008, 12.011, 15.999, 14.007, 32.06];

/// Constante de force typique (N/m) selon les atomes de la liaison.
fn bond_force_constant(k1: u8, k2: u8) -> f32 {
    let has_h = k1 == 0 || k2 == 0;
    let has_double = false; // approximé : on prend le cas simple
    let base = if has_h {
        // X-H : 500 (C-H) à 700 (O-H) N/m
        match (k1, k2) {
            (0, 2) | (2, 0) => 780.0, // O-H
            (0, 3) | (3, 0) => 700.0, // N-H
            _ => 520.0,               // C-H
        }
    } else {
        // X-Y lourds : 300-450 N/m
        match (k1, k2) {
            (2, 2) => 480.0, // O=O
            (1, 2) | (2, 1) => 450.0, // C-O
            (1, 1) => 440.0,          // C=C
            _ => 350.0,
        }
    };
    if has_double { base * 1.6 } else { base }
}

/// Spectre « synthétique » de la molécule courante : pour chaque liaison,
/// élongation harmonique (nombre d'onde) + longueur d'onde associée.
struct SpectroLine {
    label: String,
    k: f32,
    mu: f32,
    wavenumber: f32,
    wavelength_nm: f32,
}

fn spectro_lines(mol: &molecules::Molecule) -> Vec<SpectroLine> {
    let mut out = Vec::new();
    for (idx, b) in mol.bonds.iter().enumerate() {
        let a1 = b.a1 - 1;
        let a2 = b.a2 - 1;
        let k1 = mol.atoms[a1].kind;
        let k2 = mol.atoms[a2].kind;
        let mu = reduce_mass(ATOMIC_MASS[k1 as usize], ATOMIC_MASS[k2 as usize]);
        let kk = bond_force_constant(k1, k2) * if b.kind == 1 { 1.6 } else { 1.0 };
        let wn = hooke_wavenumber(kk, mu);
        let lambda_nm = if wn > 1e-3 { 1.0e7 / wn } else { f32::INFINITY };
        out.push(SpectroLine {
            label: format!("{}-{} #{}", ELEMENT_SYMBOLS[k1 as usize], ELEMENT_SYMBOLS[k2 as usize], idx + 1),
            k: kk,
            mu,
            wavenumber: wn,
            wavelength_nm: lambda_nm,
        });
    }
    out
}

/// Détecte une molécule linéaire : tous les atomes alignés sur une droite.
/// On prend l'axe le plus étalé puis on mesure l'écart perpendiculaire max.
fn is_linear_molecule(mol: &molecules::Molecule) -> bool {
    if mol.atoms.len() <= 2 { return true; }
    let (c, _) = molecule_plane(mol);
    let mut best_axis = vec3(1.0, 0.0, 0.0);
    let mut best_spread = -1.0f32;
    for cand in [
        vec3(1.0, 0.0, 0.0),
        vec3(0.0, 1.0, 0.0),
        vec3(0.0, 0.0, 1.0),
        vec3(1.0, 1.0, 1.0).normalize(),
        vec3(1.0, -1.0, 0.0).normalize(),
        vec3(1.0, 0.0, -1.0).normalize(),
        vec3(0.0, 1.0, -1.0).normalize(),
    ] {
        let mut sum = 0.0f32;
        let mut cnt = 0.0f32;
        for a in mol.atoms {
            let d = (vec3(a.x, a.y, a.z) - c).dot(cand).abs();
            sum += d; cnt += 1.0;
        }
        let spread = sum / cnt.max(1.0);
        if spread > best_spread { best_spread = spread; best_axis = cand; }
    }
    let mut max_dev = 0.0f32;
    let mut max_len = 0.0f32;
    for a in mol.atoms {
        let rel = vec3(a.x, a.y, a.z) - c;
        let along = rel.dot(best_axis);
        let perp = (rel - best_axis * along).length();
        if perp > max_dev { max_dev = perp; }
        if rel.length() > max_len { max_len = rel.length(); }
    }
    max_dev < (max_len * 0.06).max(8.0)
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
    let mut anim_t: f32 = 0.0;
    let mut paused: bool = false;
    let mut show_spectro: bool = true;

    loop {
        let dt = get_frame_time();
        let screen_w = screen_width();
        let screen_h = screen_height();
        let panel_w = (screen_w * 0.28).max(250.0).min(330.0);
        let view_x = panel_w as i32;
        let view_w = (screen_w - panel_w) as i32;
        let view_h = screen_h as i32;

        // Temps d'animation
        if !paused { anim_t += dt; }
        if is_key_pressed(KeyCode::Space) { paused = !paused; }
        if is_key_pressed(KeyCode::S) { show_spectro = !show_spectro; }
        if is_key_pressed(KeyCode::Tab) { paused = !paused; }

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

        let mol = &MOLECULES[mol_index];
        let n_atoms = mol.atoms.len();
        let linear = is_linear_molecule(mol);
        let n_vib = vibration_mode_count(n_atoms, linear);
        let modes = build_modes(mol, n_vib);

        // Disposition en grille des vues (une par mode de vibration)
        let n_views = modes.len().max(1);
        let cols = ((n_views as f32).sqrt().ceil() as usize).max(1).min(n_views);
        let rows = (n_views + cols - 1) / cols;
        let cell_w = (view_w as f32) / cols as f32;
        let cell_h = (view_h as f32) / rows as f32;

        let trans_disp: Vec<Vec<Vec3>> = modes
            .iter()
            .map(|m| mode_displacement(mol, m, mode_phase(m, anim_t + mode_anim_seed(m) * 0.37)))
            .collect();

        for (vi, mode) in modes.iter().enumerate() {
            let col = vi % cols;
            let row = vi / cols;
            let vx = view_x + (col as f32 * cell_w) as i32;
            let vy = (row as f32 * cell_h) as i32;
            let vw = cell_w as i32;
            let vh = cell_h as i32;
            if vw <= 0 || vh <= 0 { continue; }

            set_camera(&Camera3D {
                position: vec3(0.0, 0.0, 150.0),
                up: vec3(0.0, 1.0, 0.0),
                target: vec3(0.0, 0.0, 0.0),
                fovy: 45.0,
                projection: Projection::Perspective,
                viewport: Some((vx, vy, vw, vh)),
                aspect: Some((vw as f32) / (vh as f32)),
                z_near: 0.1,
                z_far: 10000.0,
                render_target: None,
            });

            let disp = &trans_disp[vi];
            let transformed: Vec<TransformedAtom> = mol.atoms.iter().enumerate().map(|(i, a)| {
                let mut p = vec3(a.x, a.y, a.z) + disp[i];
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

            let local_scale = scale * (1.0 / cols as f32).max(0.55);
            draw_grid(vec3(trans.x, trans.y, 0.0), local_scale);
            let _ = mode;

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
            for (item, _d) in items {
                match item {
                    DrawItem::Atom { idx } => draw_atom(&transformed[idx]),
                    DrawItem::Bond { a1, a2, style, kind } => draw_bond_segment(&transformed[a1], &transformed[a2], style, kind),
                }
            }
        }

        // ================= PANNEAU D'INFORMATIONS =================
        set_default_camera();
        draw_rectangle(0.0, 0.0, panel_w, screen_h, PANEL_COLOR);
        let margin = 16.0;
        let col_w = panel_w - 2.0 * margin;
        let mut y = 26.0;
        let c_label = Color::from_rgba(150, 165, 190, 255);
        let c_text = Color::from_rgba(225, 228, 236, 255);
        let c_value = Color::from_rgba(255, 235, 160, 255);

        // --- En-tête ---
        draw_text(&format!("{} ({}/{})", MOLECULE_NAMES[mol_index], mol_index + 1, MOLECULE_COUNT), margin, y, 22.0, WHITE);
        y += 26.0;

        // Formule brute colorée
        let formula = molecule_formula_counts(mol);
        let mut x_form = margin;
        let big_font = 44.0;
        let sub_font = 22.0;
        for (kind, count) in &formula {
            let sym = ELEMENT_SYMBOLS[*kind as usize];
            let sym_w = sym.len() as f32 * big_font * 0.55;
            draw_text(sym, x_form, y, big_font, ATOM_COLORS[*kind as usize]);
            if *count > 1 {
                draw_text(&count.to_string(), x_form + sym_w + 1.0, y + big_font * 0.45, sub_font, ATOM_COLORS[*kind as usize]);
                x_form += sym_w + sub_font * 0.6 + 6.0;
            } else {
                x_form += sym_w + 6.0;
            }
        }
        y += big_font + 12.0;

        // --- Géométrie ---
        draw_text("GEOMETRIE", margin, y, 15.0, c_label); y += 18.0;
        let angs = bond_angles(mol);
        let mut shown = 0;
        for (center, a, b, ang) in &angs {
            if shown >= 4 { break; }
            let la = format!("{}{}", ELEMENT_SYMBOLS[mol.atoms[*a].kind as usize], *a + 1);
            let lb = format!("{}{}", ELEMENT_SYMBOLS[mol.atoms[*b].kind as usize], *b + 1);
            let lc = format!("{}{}", ELEMENT_SYMBOLS[mol.atoms[*center].kind as usize], *center + 1);
            draw_text(&format!("angle {}-{}-{} :", la, lc, lb), margin, y, 13.0, c_text);
            draw_text(&format!("{:.1} deg", ang), margin + col_w - 52.0, y, 13.0, c_value);
            y += 16.0;
            shown += 1;
        }
        if shown == 0 {
            draw_text("molecule lineaire / diatomique", margin, y, 13.0, c_text);
            y += 16.0;
        }
        let (_, base_normal) = molecule_plane(mol);
        let plane_ang = plane_vs_screen_angle(base_normal, rot_y, rot_z);
        draw_text("plan molecule / ecran :", margin, y, 13.0, c_text);
        draw_text(&format!("{:.1} deg", plane_ang), margin + col_w - 52.0, y, 13.0, c_value);
        y += 16.0;
        let mut lsum = 0.0;
        for b in mol.bonds { lsum += bond_length(mol, b.a1 - 1, b.a2 - 1); }
        if !mol.bonds.is_empty() {
            draw_text("longueur liaison moy. :", margin, y, 13.0, c_text);
            draw_text(&format!("{:.1} pm", lsum / mol.bonds.len() as f32), margin + col_w - 74.0, y, 13.0, c_value);
            y += 16.0;
        }

        // --- Modèles ---
        y += 6.0;
        draw_text("MODES VIBRATOIRES", margin, y, 15.0, c_label); y += 18.0;
        let lin_txt = if linear { "lineaire" } else { "non lineaire" };
        draw_text(&format!("{} atomes, {}", n_atoms, lin_txt), margin, y, 13.0, c_text); y += 16.0;
        let formula_modes = if linear {
            format!("3N-5 = 3x{}-5 = {}", n_atoms, n_vib)
        } else {
            format!("3N-6 = 3x{}-6 = {}", n_atoms, n_vib)
        };
        draw_text(&formula_modes, margin, y, 13.0, c_value); y += 16.0;
        draw_text(&format!("modes affiches : {} (grille)", modes.len()), margin, y, 13.0, c_text); y += 16.0;

        // --- Spectroscopie ---
        y += 6.0;
        draw_text("SPECTROSCOPIE (IR)", margin, y, 15.0, c_label); y += 18.0;
        let lines_spectro = spectro_lines(mol);
        let mut shown_s = 0;
        for sl in &lines_spectro {
            if shown_s >= 4 { break; }
            draw_text(&format!("{}", sl.label), margin, y, 12.0, c_text);
            draw_text(&format!("{:7.1} cm-1", sl.wavenumber), margin + 58.0, y, 12.0, c_value);
            y += 14.0;
            let lam = if sl.wavelength_nm.is_finite() {
                format!("   lambda = {:6.2} um  (mu={:.2} u, k={:.0} N/m)", sl.wavelength_nm / 1000.0, sl.mu, sl.k)
            } else {
                "   lambda = infini".to_string()
            };
            draw_text(&lam, margin + 6.0, y, 11.0, Color::from_rgba(170, 176, 190, 255));
            y += 16.0;
            shown_s += 1;
        }
        if lines_spectro.is_empty() {
            draw_text("pas de liaison", margin, y, 12.0, c_text); y += 14.0;
        }

        // --- Rotation ---
        y += 6.0;
        draw_text("ROTATION", margin, y, 15.0, c_label); y += 18.0;
        let ia = principal_inertia(mol, vec3(1.0, 0.0, 0.0));
        let ib = principal_inertia(mol, vec3(0.0, 1.0, 0.0));
        let ic = principal_inertia(mol, vec3(0.0, 0.0, 1.0));
        let ba = rotational_constant(ia);
        let bb = rotational_constant(ib);
        let bc = rotational_constant(ic);
        draw_text(&format!("Ix = {:.2} (x1e-47 kg.m2)", ia), margin, y, 12.0, c_text); y += 14.0;
        draw_text(&format!("Iy = {:.2} (x1e-47 kg.m2)", ib), margin, y, 12.0, c_text); y += 14.0;
        draw_text(&format!("Iz = {:.2} (x1e-47 kg.m2)", ic), margin, y, 12.0, c_text); y += 14.0;
        draw_text(&format!("Bx={:.3} By={:.3} Bz={:.3} cm-1", ba, bb, bc), margin, y, 12.0, c_value); y += 14.0;
        draw_text("raie J->J+1 : nu = 2B(J+1)", margin, y, 12.0, c_text); y += 14.0;

        // --- Composition nommee ---
        y += 4.0;
        draw_text("COMPOSITION", margin, y, 15.0, c_label); y += 17.0;
        for (kind, count) in &formula {
            draw_circle(margin + 5.0, y - 4.0, 4.5, ATOM_COLORS[*kind as usize]);
            draw_text(&format!("{} {} : {}", ELEMENT_SYMBOLS[*kind as usize], ELEMENT_NAMES[*kind as usize], count), margin + 16.0, y, 12.0, c_text);
            y += 14.0;
        }

        // --- Formules ---
        y += 4.0;
        draw_text("FORMULES", margin, y, 15.0, c_label); y += 17.0;
        let formulas: [(&str, &str); 5] = [
            ("Hooke", "nu_bar = 1/(2*pi*c) * sqrt(k/mu)"),
            ("masse reduite", "mu = m1*m2/(m1+m2)"),
            ("lambda (vide)", "lambda = 1/nu_bar"),
            ("E photon", "E = h*c*nu_bar = h*nu"),
            ("Rotation", "nu_rot = 2B(J+1), B = h/(8*pi^2*I)"),
        ];
        for (nm, frm) in formulas {
            draw_text(nm, margin, y, 12.0, Color::from_rgba(150, 200, 255, 255));
            draw_text(frm, margin + 66.0, y, 12.0, c_text);
            y += 14.0;
        }
        if y > screen_h - 100.0 { /* débordement possible : on s'arrête */ }

        // --- Légende Cram (bas) ---
        let ly = screen_h - 62.0;
        draw_text("Cram : wedge plein=vers toi | hache=loin | gris=plan", margin, ly, 11.0, Color::from_rgba(180, 185, 200, 255));

        // --- Etiquette de chaque vue ---
        for (vi, mode) in modes.iter().enumerate() {
            let col = vi % cols;
            let row = vi / cols;
            let vx = view_x as f32 + col as f32 * cell_w;
            let vy = row as f32 * cell_h;
            let label = format!("[{}] {}", vi + 1, mode.label);
            let tw = measure_text(&label, None, 12, 1.0).width;
            draw_rectangle(vx + 4.0, vy + 3.0, tw + 10.0, 18.0, Color::from_rgba(0, 0, 0, 140));
            draw_text(&label, vx + 9.0, vy + 16.0, 12.0, Color::from_rgba(255, 255, 255, 235));
            let mode_val = match mode.kind {
                VibKind::Bend => "delta : 300-1600 cm-1 (IR faible)",
                VibKind::SymStretch | VibKind::AsymStretch | VibKind::Stretch => "nu : 1000-4000 cm-1 (IR fort)",
                _ => "rho/omega/tau : 200-1200 cm-1",
            };
            draw_text(mode_val, vx + 9.0, vy + 31.0, 11.0, Color::from_rgba(190, 210, 240, 235));
        }

        // --- Bandeau d'aide ---
        let paused_txt = if paused { "PAUSE" } else { "ANIMATION" };
        draw_text(
            &format!("{} | fleches: molecule | Espace: pause ({}) | molette: zoom | glisser: rotation", "", paused_txt),
            panel_w + 10.0,
            screen_h - 8.0,
            13.0,
            Color::from_rgba(190, 195, 210, 255),
        );
        let _ = show_spectro;

        draw_line(panel_w, 0.0, panel_w, screen_h, 2.0, Color::from_rgba(60, 62, 75, 255));
        next_frame().await;
    }
}
