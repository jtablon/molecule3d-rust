// Auto-generated from molecule3D.swf DoAction.as
#![allow(dead_code)]

#[derive(Clone, Copy, Debug)]
pub struct Atom {
    pub kind: u8, // 0=H, 1=C, 2=O, 3=N, 4=S
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Bond {
    pub kind: u8, // 0=L1 (simple), 1=L2 (double)
    pub a1: usize,
    pub a2: usize,
}

pub struct Molecule {
    pub name: &'static str,
    pub atoms: &'static [Atom],
    pub bonds: &'static [Bond],
}

static EAU_ATOMS: &[Atom] = &[
    Atom { kind: 2, x: 0.0, y: 0.0, z: -30.6 }, // idx 1
    Atom { kind: 0, x: 0.0, y: 79.0, z: 30.6 }, // idx 2
    Atom { kind: 0, x: 0.0, y: -79.0, z: 30.6 }, // idx 3
];

static EAU_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
];

static CO2_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 0.0, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 2, x: 0.0, y: 110.0, z: 0.0 }, // idx 2
    Atom { kind: 2, x: 0.0, y: -110.0, z: 0.0 }, // idx 3
];

static CO2_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 1, a1: 1, a2: 3 },
];

static DIOXYGENE_ATOMS: &[Atom] = &[
    Atom { kind: 2, x: 0.0, y: -55.6, z: 0.0 }, // idx 1
    Atom { kind: 2, x: 0.0, y: 55.6, z: 0.0 }, // idx 2
];

static DIOXYGENE_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
];

static SO2_ATOMS: &[Atom] = &[
    Atom { kind: 4, x: -48.4, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 2, x: 48.5, y: 0.0, z: -115.6 }, // idx 2
    Atom { kind: 2, x: 48.5, y: 0.0, z: 115.6 }, // idx 3
];

static SO2_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 1, a1: 1, a2: 3 },
];

static NH3_ATOMS: &[Atom] = &[
    Atom { kind: 3, x: 0.0, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 0, x: 0.0, y: 109.0, z: 0.0 }, // idx 2
    Atom { kind: 0, x: 51.4, y: -36.4, z: 89.0 }, // idx 3
    Atom { kind: 0, x: 51.4, y: -36.4, z: -89.0 }, // idx 4
];

static NH3_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
];

static METHANE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 0.0, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 0, x: 109.0, y: 0.0, z: 0.0 }, // idx 2
    Atom { kind: 0, x: -36.3, y: 102.8, z: 0.0 }, // idx 3
    Atom { kind: 0, x: -36.3, y: -51.4, z: 89.0 }, // idx 4
    Atom { kind: 0, x: -36.3, y: -51.4, z: -89.0 }, // idx 5
];

static METHANE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 5 },
];

static ETHANE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -75.2, y: 0.1, z: -14.1 }, // idx 1
    Atom { kind: 1, x: 75.2, y: -0.1, z: 14.1 }, // idx 2
    Atom { kind: 0, x: -115.8, y: 99.1, z: 7.0 }, // idx 3
    Atom { kind: 0, x: -124.0, y: -73.7, z: 49.6 }, // idx 4
    Atom { kind: 0, x: -92.4, y: -24.9, z: -118.8 }, // idx 5
    Atom { kind: 0, x: 115.8, y: -99.1, z: -7.0 }, // idx 6
    Atom { kind: 0, x: 92.4, y: 24.9, z: 118.8 }, // idx 7
    Atom { kind: 0, x: 124.0, y: 73.7, z: -49.6 }, // idx 8
];

static ETHANE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 6 },
    Bond { kind: 0, a1: 2, a2: 7 },
    Bond { kind: 0, a1: 2, a2: 8 },
];

static PROPENE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -48.2, y: -135.0, z: 0.0 }, // idx 1
    Atom { kind: 1, x: -47.7, y: 5.1, z: 0.0 }, // idx 2
    Atom { kind: 0, x: -142.0, y: -188.5, z: 0.0 }, // idx 3
    Atom { kind: 0, x: 45.0, y: -189.6, z: 0.0 }, // idx 4
    Atom { kind: 0, x: -141.2, y: 59.2, z: 0.0 }, // idx 5
    Atom { kind: 1, x: 84.4, y: 82.0, z: 0.0 }, // idx 6
    Atom { kind: 0, x: 141.7, y: 56.0, z: -89.0 }, // idx 7
    Atom { kind: 0, x: 141.0, y: 56.0, z: 89.0 }, // idx 8
    Atom { kind: 0, x: 63.9, y: 189.0, z: 0.0 }, // idx 9
];

static PROPENE_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 2, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 6 },
    Bond { kind: 0, a1: 6, a2: 7 },
    Bond { kind: 0, a1: 6, a2: 8 },
    Bond { kind: 0, a1: 6, a2: 9 },
];

static METHYLPROPANE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 128.2, y: 34.5, z: -54.3 }, // idx 1
    Atom { kind: 1, x: -0.9, y: -37.1, z: -12.8 }, // idx 2
    Atom { kind: 1, x: -122.1, y: 35.0, z: -72.0 }, // idx 3
    Atom { kind: 1, x: -11.8, y: -41.7, z: 139.6 }, // idx 4
    Atom { kind: 0, x: 139.0, y: 28.0, z: -162.7 }, // idx 5
    Atom { kind: 0, x: 213.0, y: -14.2, z: -5.9 }, // idx 6
    Atom { kind: 0, x: 122.7, y: 139.2, z: -24.3 }, // idx 7
    Atom { kind: 0, x: 2.0, y: -139.2, z: -51.1 }, // idx 8
    Atom { kind: 0, x: -113.2, y: 38.1, z: -180.6 }, // idx 9
    Atom { kind: 0, x: -127.3, y: 136.9, z: -33.5 }, // idx 10
    Atom { kind: 0, x: -213.0, y: -18.7, z: -44.8 }, // idx 11
    Atom { kind: 0, x: -12.6, y: 59.5, z: 180.0 }, // idx 12
    Atom { kind: 0, x: 73.3, y: -96.1, z: 180.6 }, // idx 13
    Atom { kind: 0, x: -104.0, y: -92.7, z: 167.8 }, // idx 14
];

static METHYLPROPANE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 2, a2: 1 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 2, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 2, a2: 8 },
    Bond { kind: 0, a1: 3, a2: 9 },
    Bond { kind: 0, a1: 3, a2: 10 },
    Bond { kind: 0, a1: 3, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 12 },
    Bond { kind: 0, a1: 4, a2: 13 },
    Bond { kind: 0, a1: 4, a2: 14 },
];

static BUT1ENE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 52.6, y: -183.4, z: 0.0 }, // idx 1
    Atom { kind: 1, x: 52.6, y: -43.4, z: 0.0 }, // idx 2
    Atom { kind: 1, x: -79.6, y: 32.9, z: 0.0 }, // idx 3
    Atom { kind: 1, x: -51.7, y: 182.9, z: 0.0 }, // idx 4
    Atom { kind: 0, x: -41.0, y: -237.4, z: 0.0 }, // idx 5
    Atom { kind: 0, x: 146.1, y: -237.4, z: 0.0 }, // idx 6
    Atom { kind: 0, x: 146.1, y: 10.6, z: 0.0 }, // idx 7
    Atom { kind: 0, x: -136.7, y: 6.6, z: 89.0 }, // idx 8
    Atom { kind: 0, x: -136.7, y: 6.6, z: -89.0 }, // idx 9
    Atom { kind: 0, x: 5.5, y: 209.2, z: -89.0 }, // idx 10
    Atom { kind: 0, x: 5.5, y: 209.2, z: 89.0 }, // idx 11
    Atom { kind: 0, x: -146.1, y: 237.4, z: 0.0 }, // idx 12
];

static BUT1ENE_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 2, a2: 7 },
    Bond { kind: 0, a1: 3, a2: 8 },
    Bond { kind: 0, a1: 3, a2: 9 },
    Bond { kind: 0, a1: 4, a2: 10 },
    Bond { kind: 0, a1: 4, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 12 },
];

static EBUT2ENE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 0.3, y: -70.1, z: 0.0 }, // idx 1
    Atom { kind: 1, x: -0.3, y: 70.1, z: 0.0 }, // idx 2
    Atom { kind: 1, x: -132.5, y: 146.7, z: 0.0 }, // idx 3
    Atom { kind: 1, x: 132.5, y: -146.7, z: 0.0 }, // idx 4
    Atom { kind: 0, x: -93.2, y: -124.3, z: 0.0 }, // idx 5
    Atom { kind: 0, x: 93.2, y: 124.3, z: 0.0 }, // idx 6
    Atom { kind: 0, x: -189.8, y: 120.7, z: 89.0 }, // idx 7
    Atom { kind: 0, x: -189.8, y: 120.7, z: -89.0 }, // idx 8
    Atom { kind: 0, x: -112.3, y: 253.9, z: 0.0 }, // idx 9
    Atom { kind: 0, x: 189.8, y: -120.7, z: 89.0 }, // idx 10
    Atom { kind: 0, x: 189.8, y: -120.7, z: -89.0 }, // idx 11
    Atom { kind: 0, x: 112.3, y: -253.9, z: 0.0 }, // idx 12
];

static EBUT2ENE_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 6 },
    Bond { kind: 0, a1: 3, a2: 7 },
    Bond { kind: 0, a1: 3, a2: 8 },
    Bond { kind: 0, a1: 3, a2: 9 },
    Bond { kind: 0, a1: 4, a2: 10 },
    Bond { kind: 0, a1: 4, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 12 },
];

static ZBUT2ENE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 47.2, y: -70.0, z: 0.0 }, // idx 1
    Atom { kind: 1, x: 46.9, y: 70.4, z: 0.0 }, // idx 2
    Atom { kind: 1, x: -84.0, y: 149.4, z: 0.0 }, // idx 3
    Atom { kind: 1, x: -83.3, y: -149.7, z: 0.0 }, // idx 4
    Atom { kind: 0, x: 141.5, y: -122.6, z: 0.0 }, // idx 5
    Atom { kind: 0, x: 140.9, y: 123.6, z: 0.0 }, // idx 6
    Atom { kind: 0, x: -141.9, y: 124.8, z: 89.0 }, // idx 7
    Atom { kind: 0, x: -141.9, y: 124.8, z: -89.0 }, // idx 8
    Atom { kind: 0, x: -61.4, y: 256.1, z: 0.0 }, // idx 9
    Atom { kind: 0, x: -141.3, y: -125.3, z: -89.0 }, // idx 10
    Atom { kind: 0, x: -141.3, y: -125.3, z: 89.0 }, // idx 11
    Atom { kind: 0, x: -60.2, y: -256.2, z: 0.0 }, // idx 12
];

static ZBUT2ENE_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 6 },
    Bond { kind: 0, a1: 3, a2: 7 },
    Bond { kind: 0, a1: 3, a2: 8 },
    Bond { kind: 0, a1: 3, a2: 9 },
    Bond { kind: 0, a1: 4, a2: 10 },
    Bond { kind: 0, a1: 4, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 12 },
];

static CYCLOHEXANE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 20.5, y: 132.2, z: -62.6 }, // idx 1
    Atom { kind: 1, x: 130.5, y: 65.4, z: 21.8 }, // idx 2
    Atom { kind: 1, x: 117.9, y: -87.8, z: 10.8 }, // idx 3
    Atom { kind: 1, x: -20.4, y: -132.1, z: 62.6 }, // idx 4
    Atom { kind: 1, x: -130.5, y: -65.4, z: -21.9 }, // idx 5
    Atom { kind: 1, x: -118.0, y: 87.8, z: -10.9 }, // idx 6
    Atom { kind: 0, x: 29.3, y: 238.6, z: -55.0 }, // idx 7
    Atom { kind: 0, x: 31.2, y: 102.9, z: -165.0 }, // idx 8
    Atom { kind: 0, x: 226.6, y: 96.0, z: -14.1 }, // idx 9
    Atom { kind: 0, x: 119.8, y: 94.6, z: 124.2 }, // idx 10
    Atom { kind: 0, x: 194.3, y: -134.3, z: 69.5 }, // idx 11
    Atom { kind: 0, x: 128.6, y: -117.2, z: -91.5 }, // idx 12
    Atom { kind: 0, x: -29.2, y: -238.5, z: 55.0 }, // idx 13
    Atom { kind: 0, x: -31.2, y: -102.8, z: 164.9 }, // idx 14
    Atom { kind: 0, x: -226.6, y: -96.2, z: 14.1 }, // idx 15
    Atom { kind: 0, x: -119.8, y: -94.7, z: -124.2 }, // idx 16
    Atom { kind: 0, x: -194.5, y: 134.1, z: -69.6 }, // idx 17
    Atom { kind: 0, x: -128.8, y: 117.2, z: 91.4 }, // idx 18
];

static CYCLOHEXANE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 1, a2: 8 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 2, a2: 9 },
    Bond { kind: 0, a1: 2, a2: 10 },
    Bond { kind: 0, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 11 },
    Bond { kind: 0, a1: 3, a2: 12 },
    Bond { kind: 0, a1: 4, a2: 5 },
    Bond { kind: 0, a1: 4, a2: 13 },
    Bond { kind: 0, a1: 4, a2: 14 },
    Bond { kind: 0, a1: 5, a2: 6 },
    Bond { kind: 0, a1: 5, a2: 15 },
    Bond { kind: 0, a1: 5, a2: 16 },
    Bond { kind: 0, a1: 6, a2: 1 },
    Bond { kind: 0, a1: 6, a2: 17 },
    Bond { kind: 0, a1: 6, a2: 18 },
];

static METHANOL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -74.8, y: -1.5, z: 2.4 }, // idx 1
    Atom { kind: 2, x: 55.8, y: 42.0, z: -27.8 }, // idx 2
    Atom { kind: 0, x: -129.3, y: -20.2, z: -90.1 }, // idx 3
    Atom { kind: 0, x: -126.3, y: 75.4, z: 60.0 }, // idx 4
    Atom { kind: 0, x: -69.9, y: -93.4, z: 60.9 }, // idx 5
    Atom { kind: 0, x: 71.6, y: 140.4, z: 13.7 }, // idx 6
];

static METHANOL_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 2, a2: 6 },
];

static ETHANOL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -42.6, y: -11.5, z: -14.7 }, // idx 1
    Atom { kind: 2, x: -59.9, y: 124.4, z: -48.1 }, // idx 2
    Atom { kind: 0, x: -75.0, y: -73.8, z: -98.1 }, // idx 3
    Atom { kind: 0, x: -102.2, y: -35.1, z: 73.5 }, // idx 4
    Atom { kind: 0, x: -164.2, y: 143.4, z: -68.9 }, // idx 5
    Atom { kind: 1, x: 104.7, y: -38.3, z: 14.7 }, // idx 6
    Atom { kind: 0, x: 137.0, y: 24.0, z: 98.1 }, // idx 7
    Atom { kind: 0, x: 164.2, y: -14.7, z: -73.5 }, // idx 8
    Atom { kind: 0, x: 118.0, y: -143.4, z: 40.5 }, // idx 9
];

static ETHANOL_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 2, a2: 5 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 6, a2: 7 },
    Bond { kind: 0, a1: 6, a2: 8 },
    Bond { kind: 0, a1: 6, a2: 9 },
];

static PROPAN1OL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 186.4, y: 18.9, z: 15.7 }, // idx 1
    Atom { kind: 1, x: 42.2, y: 59.4, z: -16.3 }, // idx 2
    Atom { kind: 1, x: -52.7, y: -58.0, z: 8.3 }, // idx 3
    Atom { kind: 2, x: -185.2, y: -18.9, z: -20.8 }, // idx 4
    Atom { kind: 0, x: 193.4, y: -10.6, z: 120.5 }, // idx 5
    Atom { kind: 0, x: 252.4, y: 103.9, z: -1.9 }, // idx 6
    Atom { kind: 0, x: 216.1, y: -64.6, z: -47.9 }, // idx 7
    Atom { kind: 0, x: 35.7, y: 91.1, z: -120.5 }, // idx 8
    Atom { kind: 0, x: 14.0, y: 142.3, z: 48.7 }, // idx 9
    Atom { kind: 0, x: -46.7, y: -88.1, z: 113.0 }, // idx 10
    Atom { kind: 0, x: -24.9, y: -142.3, z: -55.0 }, // idx 11
    Atom { kind: 0, x: -252.4, y: -101.7, z: -3.6 }, // idx 12
];

static PROPAN1OL_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 2, a2: 8 },
    Bond { kind: 0, a1: 2, a2: 9 },
    Bond { kind: 0, a1: 3, a2: 10 },
    Bond { kind: 0, a1: 3, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 12 },
];

static PROPAN2OL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -22.9, y: -122.6, z: 41.2 }, // idx 1
    Atom { kind: 0, x: -12.4, y: -156.9, z: -62.4 }, // idx 2
    Atom { kind: 0, x: 54.0, y: -169.5, z: 102.9 }, // idx 3
    Atom { kind: 1, x: -4.7, y: 28.8, z: 47.1 }, // idx 4
    Atom { kind: 0, x: -20.9, y: 66.2, z: 152.2 }, // idx 5
    Atom { kind: 1, x: 134.5, y: 69.4, z: -4.9 }, // idx 6
    Atom { kind: 0, x: 143.1, y: 39.1, z: -91.4 }, // idx 7
    Atom { kind: 0, x: 205.4, y: 22.1, z: 57.5 }, // idx 8
    Atom { kind: 0, x: 142.4, y: 162.4, z: 2.1 }, // idx 9
    Atom { kind: 2, x: -103.6, y: 92.6, z: -33.5 }, // idx 10
    Atom { kind: 0, x: -121.8, y: -149.7, z: 79.4 }, // idx 11
    Atom { kind: 0, x: -204.6, y: 67.7, z: 4.2 }, // idx 12
];

static PROPAN2OL_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 6 },
    Bond { kind: 0, a1: 4, a2: 5 },
    Bond { kind: 0, a1: 4, a2: 10 },
    Bond { kind: 0, a1: 6, a2: 7 },
    Bond { kind: 0, a1: 6, a2: 8 },
    Bond { kind: 0, a1: 6, a2: 9 },
    Bond { kind: 0, a1: 10, a2: 12 },
];

static METH2BUTAN2OL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -154.3, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 1, x: 0.0, y: 0.0, z: 0.0 }, // idx 2
    Atom { kind: 1, x: 49.9, y: 146.3, z: 0.0 }, // idx 3
    Atom { kind: 1, x: 203.7, y: 153.3, z: 11.6 }, // idx 4
    Atom { kind: 1, x: 50.7, y: -76.3, z: -124.3 }, // idx 5
    Atom { kind: 2, x: 47.3, y: -64.8, z: 118.6 }, // idx 6
    Atom { kind: 0, x: -190.6, y: 51.8, z: 88.8 }, // idx 7
    Atom { kind: 0, x: -191.2, y: -102.6, z: 0.7 }, // idx 8
    Atom { kind: 0, x: -191.0, y: 50.9, z: -89.1 }, // idx 9
    Atom { kind: 0, x: 6.4, y: 198.1, z: 85.4 }, // idx 10
    Atom { kind: 0, x: 18.1, y: 196.1, z: -91.6 }, // idx 11
    Atom { kind: 0, x: 250.0, y: 112.1, z: -77.9 }, // idx 12
    Atom { kind: 0, x: 236.3, y: 96.8, z: 98.9 }, // idx 13
    Atom { kind: 0, x: 234.3, y: 257.3, z: 22.6 }, // idx 14
    Atom { kind: 0, x: 22.8, y: -22.1, z: -214.7 }, // idx 15
    Atom { kind: 0, x: 6.0, y: -175.7, z: -126.8 }, // idx 16
    Atom { kind: 0, x: 159.0, y: -86.6, z: -120.0 }, // idx 17
    Atom { kind: 0, x: 16.8, y: -156.1, z: 121.2 }, // idx 18
];

static METH2BUTAN2OL_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 1, a2: 8 },
    Bond { kind: 0, a1: 1, a2: 9 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 2, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 6 },
    Bond { kind: 0, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 10 },
    Bond { kind: 0, a1: 3, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 12 },
    Bond { kind: 0, a1: 4, a2: 13 },
    Bond { kind: 0, a1: 4, a2: 14 },
    Bond { kind: 0, a1: 5, a2: 15 },
    Bond { kind: 0, a1: 5, a2: 16 },
    Bond { kind: 0, a1: 5, a2: 17 },
    Bond { kind: 0, a1: 6, a2: 18 },
];

static METH2PROPAN2OL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -154.3, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 1, x: 3.0, y: 0.0, z: 0.0 }, // idx 2
    Atom { kind: 1, x: 51.7, y: 145.3, z: 0.0 }, // idx 3
    Atom { kind: 1, x: 52.4, y: -73.6, z: -125.1 }, // idx 4
    Atom { kind: 2, x: 47.9, y: -65.8, z: 117.8 }, // idx 5
    Atom { kind: 0, x: -190.8, y: 50.8, z: 89.2 }, // idx 6
    Atom { kind: 0, x: -190.9, y: -102.7, z: -0.4 }, // idx 7
    Atom { kind: 0, x: -191.1, y: 51.7, z: -88.6 }, // idx 8
    Atom { kind: 0, x: 15.3, y: 197.0, z: 88.8 }, // idx 9
    Atom { kind: 0, x: 16.2, y: 197.0, z: -89.1 }, // idx 10
    Atom { kind: 0, x: 160.7, y: 145.1, z: 0.7 }, // idx 11
    Atom { kind: 0, x: 17.7, y: -22.6, z: -215.0 }, // idx 12
    Atom { kind: 0, x: 15.6, y: -176.2, z: -125.3 }, // idx 13
    Atom { kind: 0, x: 161.4, y: -74.5, z: -123.9 }, // idx 14
    Atom { kind: 0, x: 16.8, y: -156.9, z: 120.1 }, // idx 15
];

static METH2PROPAN2OL_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 1, a2: 8 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 2, a2: 4 },
    Bond { kind: 0, a1: 2, a2: 5 },
    Bond { kind: 0, a1: 3, a2: 9 },
    Bond { kind: 0, a1: 3, a2: 10 },
    Bond { kind: 0, a1: 3, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 12 },
    Bond { kind: 0, a1: 4, a2: 13 },
    Bond { kind: 0, a1: 4, a2: 14 },
    Bond { kind: 0, a1: 5, a2: 15 },
];

static METH2PROPAN1OL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -154.3, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 1, x: 0.0, y: 0.0, z: 0.0 }, // idx 2
    Atom { kind: 1, x: 51.1, y: 145.7, z: 0.0 }, // idx 3
    Atom { kind: 2, x: 194.1, y: 149.1, z: 6.1 }, // idx 4
    Atom { kind: 1, x: 52.1, y: -76.1, z: -124.1 }, // idx 5
    Atom { kind: 0, x: -190.9, y: -102.7, z: 17.0 }, // idx 6
    Atom { kind: 0, x: -190.9, y: 50.0, z: -89.6 }, // idx 7
    Atom { kind: 0, x: -190.9, y: 52.5, z: 88.2 }, // idx 8
    Atom { kind: 0, x: 35.5, y: -50.3, z: 89.9 }, // idx 9
    Atom { kind: 0, x: 16.9, y: 196.9, z: -90.1 }, // idx 10
    Atom { kind: 0, x: 11.3, y: 197.2, z: 87.4 }, // idx 11
    Atom { kind: 0, x: 231.9, y: 127.4, z: -79.7 }, // idx 12
    Atom { kind: 0, x: 20.5, y: -23.7, z: -214.6 }, // idx 13
    Atom { kind: 0, x: 9.4, y: -176.7, z: -124.8 }, // idx 14
    Atom { kind: 0, x: 159.9, y: -82.9, z: -121.1 }, // idx 15
];

static METH2PROPAN1OL_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 1, a2: 8 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 2, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 9 },
    Bond { kind: 0, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 10 },
    Bond { kind: 0, a1: 3, a2: 11 },
    Bond { kind: 0, a1: 4, a2: 12 },
    Bond { kind: 0, a1: 5, a2: 13 },
    Bond { kind: 0, a1: 5, a2: 14 },
    Bond { kind: 0, a1: 5, a2: 15 },
];

static METHANAL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 0.0, y: -44.2, z: 0.0 }, // idx 1
    Atom { kind: 2, x: 0.0, y: 92.8, z: 0.0 }, // idx 2
    Atom { kind: 0, x: -93.5, y: -98.2, z: 0.0 }, // idx 3
    Atom { kind: 0, x: 93.5, y: -98.2, z: 0.0 }, // idx 4
];

static METHANAL_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
];

static ETHANAL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -47.9, y: 20.6, z: 0.0 }, // idx 1
    Atom { kind: 2, x: -47.9, y: 157.6, z: 0.0 }, // idx 2
    Atom { kind: 1, x: 84.3, y: -55.7, z: 0.0 }, // idx 3
    Atom { kind: 0, x: -141.4, y: -33.4, z: 0.0 }, // idx 4
    Atom { kind: 0, x: 141.4, y: -29.4, z: 89.0 }, // idx 5
    Atom { kind: 0, x: 141.4, y: -29.4, z: -89.0 }, // idx 6
    Atom { kind: 0, x: 64.3, y: -162.9, z: 0.0 }, // idx 7
];

static ETHANAL_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 5 },
    Bond { kind: 0, a1: 3, a2: 6 },
    Bond { kind: 0, a1: 3, a2: 7 },
];

static PROPANAL_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -154.2, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 1, x: 0.0, y: 0.0, z: 0.0 }, // idx 2
    Atom { kind: 1, x: 51.6, y: 141.1, z: 0.0 }, // idx 3
    Atom { kind: 2, x: 169.3, y: 161.7, z: -14.3 }, // idx 4
    Atom { kind: 0, x: -190.6, y: -102.7, z: -0.7 }, // idx 5
    Atom { kind: 0, x: -190.7, y: 51.9, z: -88.6 }, // idx 6
    Atom { kind: 0, x: -190.8, y: 50.6, z: 89.3 }, // idx 7
    Atom { kind: 0, x: 36.2, y: -51.6, z: -88.9 }, // idx 8
    Atom { kind: 0, x: 36.3, y: -51.8, z: 88.8 }, // idx 9
    Atom { kind: 0, x: -17.3, y: 226.2, z: 23.8 }, // idx 10
];

static PROPANAL_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 2, a2: 8 },
    Bond { kind: 0, a1: 2, a2: 9 },
    Bond { kind: 1, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 10 },
];

static PROPANONE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 0.0, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 1, x: 150.2, y: 0.0, z: 0.0 }, // idx 2
    Atom { kind: 1, x: -75.0, y: 130.2, z: 0.0 }, // idx 3
    Atom { kind: 2, x: -60.1, y: -104.1, z: -7.3 }, // idx 4
    Atom { kind: 0, x: 186.4, y: 101.2, z: 18.0 }, // idx 5
    Atom { kind: 0, x: 186.6, y: -66.1, z: 78.7 }, // idx 6
    Atom { kind: 0, x: 186.6, y: -35.0, z: -96.6 }, // idx 7
    Atom { kind: 0, x: -5.8, y: 212.3, z: 18.7 }, // idx 8
    Atom { kind: 0, x: -123.0, y: 144.4, z: -96.9 }, // idx 9
    Atom { kind: 0, x: -151.0, y: 128.3, z: 78.1 }, // idx 10
];

static PROPANONE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 1, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 2, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 6 },
    Bond { kind: 0, a1: 2, a2: 7 },
    Bond { kind: 0, a1: 3, a2: 8 },
    Bond { kind: 0, a1: 3, a2: 9 },
    Bond { kind: 0, a1: 3, a2: 10 },
];

static BUTANONE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -18.0, y: -94.1, z: 48.4 }, // idx 1
    Atom { kind: 1, x: -82.7, y: 8.8, z: -44.6 }, // idx 2
    Atom { kind: 1, x: 130.6, y: -127.4, z: 35.1 }, // idx 3
    Atom { kind: 2, x: -94.0, y: -158.0, z: 142.9 }, // idx 4
    Atom { kind: 0, x: -66.4, y: -20.8, z: -148.2 }, // idx 5
    Atom { kind: 0, x: -190.0, y: 12.7, z: -25.0 }, // idx 6
    Atom { kind: 0, x: 190.0, y: -46.2, z: 77.2 }, // idx 7
    Atom { kind: 0, x: 155.9, y: -140.0, z: -70.1 }, // idx 8
    Atom { kind: 0, x: 152.2, y: -219.9, z: 88.7 }, // idx 9
    Atom { kind: 1, x: -22.6, y: 147.7, z: -21.4 }, // idx 10
    Atom { kind: 0, x: 83.9, y: 146.3, z: -44.7 }, // idx 11
    Atom { kind: 0, x: -36.4, y: 176.9, z: 82.7 }, // idx 12
    Atom { kind: 0, x: -72.9, y: 219.9, z: -85.8 }, // idx 13
];

static BUTANONE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 1, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 2, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 6 },
    Bond { kind: 0, a1: 2, a2: 10 },
    Bond { kind: 0, a1: 3, a2: 7 },
    Bond { kind: 0, a1: 3, a2: 8 },
    Bond { kind: 0, a1: 3, a2: 9 },
    Bond { kind: 0, a1: 10, a2: 11 },
    Bond { kind: 0, a1: 10, a2: 12 },
    Bond { kind: 0, a1: 10, a2: 13 },
];

static ACIDEMETHANOIQUE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: -42.6, y: -31.0, z: -30.3 }, // idx 1
    Atom { kind: 2, x: -42.6, y: 106.0, z: -30.3 }, // idx 2
    Atom { kind: 2, x: 79.5, y: -101.5, z: -30.3 }, // idx 3
    Atom { kind: 0, x: -136.2, y: -85.0, z: -30.3 }, // idx 4
    Atom { kind: 0, x: 136.2, y: -75.4, z: 57.9 }, // idx 5
];

static ACIDEMETHANOIQUE_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 5 },
];

static ACIDEETHANOIQUE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 0.0, y: 0.0, z: 0.0 }, // idx 1
    Atom { kind: 2, x: 120.4, y: 0.0, z: 0.0 }, // idx 2
    Atom { kind: 2, x: -67.2, y: 116.4, z: 0.0 }, // idx 3
    Atom { kind: 1, x: -75.1, y: -130.1, z: -5.8 }, // idx 4
    Atom { kind: 0, x: -8.3, y: 188.3, z: -31.5 }, // idx 5
    Atom { kind: 0, x: -86.0, y: -170.5, z: 94.8 }, // idx 6
    Atom { kind: 0, x: -20.3, y: -201.1, z: -67.8 }, // idx 7
    Atom { kind: 0, x: -173.7, y: -112.8, z: -48.9 }, // idx 8
];

static ACIDEETHANOIQUE_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 5 },
    Bond { kind: 0, a1: 4, a2: 6 },
    Bond { kind: 0, a1: 4, a2: 7 },
    Bond { kind: 0, a1: 4, a2: 8 },
];

static ACIDEPROPANOIQUE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 64.4, y: 21.5, z: 61.3 }, // idx 1
    Atom { kind: 2, x: 65.3, y: 158.5, z: 64.1 }, // idx 2
    Atom { kind: 2, x: 186.4, y: -49.3, z: 61.2 }, // idx 3
    Atom { kind: 1, x: -68.5, y: -54.3, z: 62.5 }, // idx 4
    Atom { kind: 1, x: -149.4, y: -21.4, z: -63.1 }, // idx 5
    Atom { kind: 0, x: 232.7, y: -41.8, z: 158.5 }, // idx 6
    Atom { kind: 0, x: -125.7, y: -25.5, z: 150.8 }, // idx 7
    Atom { kind: 0, x: -49.0, y: -161.5, z: 65.4 }, // idx 8
    Atom { kind: 0, x: -92.3, y: -48.9, z: -151.8 }, // idx 9
    Atom { kind: 0, x: -171.6, y: 85.3, z: -65.9 }, // idx 10
    Atom { kind: 0, x: -242.8, y: -77.8, z: -61.5 }, // idx 11
];

static ACIDEPROPANOIQUE_BONDS: &[Bond] = &[
    Bond { kind: 1, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 3 },
    Bond { kind: 0, a1: 1, a2: 4 },
    Bond { kind: 0, a1: 4, a2: 5 },
    Bond { kind: 0, a1: 3, a2: 6 },
    Bond { kind: 0, a1: 4, a2: 7 },
    Bond { kind: 0, a1: 4, a2: 8 },
    Bond { kind: 0, a1: 5, a2: 9 },
    Bond { kind: 0, a1: 5, a2: 10 },
    Bond { kind: 0, a1: 5, a2: 11 },
];

static METHANOATEMETHYLE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 28.1, y: -145.9, z: -48.6 }, // idx 1
    Atom { kind: 2, x: 28.1, y: -4.9, z: -48.6 }, // idx 2
    Atom { kind: 1, x: -38.4, y: 42.1, z: 66.5 }, // idx 3
    Atom { kind: 2, x: -50.9, y: 176.8, z: 88.2 }, // idx 4
    Atom { kind: 0, x: 79.4, y: -182.2, z: 40.4 }, // idx 5
    Atom { kind: 0, x: 79.4, y: -182.2, z: -137.6 }, // idx 6
    Atom { kind: 0, x: -74.7, y: -182.2, z: -48.6 }, // idx 7
    Atom { kind: 0, x: -79.4, y: -28.0, z: 137.6 }, // idx 8
];

static METHANOATEMETHYLE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 1, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 8 },
];

static ETHANOATEMETHYLE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 116.7, y: -147.2, z: 13.0 }, // idx 1
    Atom { kind: 2, x: 124.4, y: -6.4, z: 15.0 }, // idx 2
    Atom { kind: 1, x: -5.2, y: 48.0, z: 3.9 }, // idx 3
    Atom { kind: 2, x: -22.7, y: 183.9, z: 3.6 }, // idx 4
    Atom { kind: 1, x: -126.0, y: -44.5, z: -7.6 }, // idx 5
    Atom { kind: 0, x: 55.7, y: -181.4, z: 96.6 }, // idx 6
    Atom { kind: 0, x: 216.9, y: -189.2, z: 21.6 }, // idx 7
    Atom { kind: 0, x: 71.5, y: -179.8, z: -80.6 }, // idx 8
    Atom { kind: 0, x: -131.6, y: -108.2, z: 80.6 }, // idx 9
    Atom { kind: 0, x: -115.8, y: -106.6, z: -96.6 }, // idx 10
    Atom { kind: 0, x: -216.9, y: 15.2, z: -15.2 }, // idx 11
];

static ETHANOATEMETHYLE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 1, a2: 8 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 1, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 3, a2: 5 },
    Bond { kind: 0, a1: 5, a2: 9 },
    Bond { kind: 0, a1: 5, a2: 10 },
    Bond { kind: 0, a1: 5, a2: 11 },
];

static METHANOATEETHYLE_ATOMS: &[Atom] = &[
    Atom { kind: 1, x: 43.5, y: -48.5, z: -41.6 }, // idx 1
    Atom { kind: 2, x: -63.6, y: 42.8, z: -51.0 }, // idx 2
    Atom { kind: 1, x: -142.7, y: 34.6, z: 65.5 }, // idx 3
    Atom { kind: 2, x: -253.1, y: 114.5, z: 79.0 }, // idx 4
    Atom { kind: 1, x: 175.7, y: 27.2, z: -49.1 }, // idx 5
    Atom { kind: 0, x: 37.7, y: -119.8, z: -123.8 }, // idx 6
    Atom { kind: 0, x: 37.5, y: -101.9, z: 53.3 }, // idx 7
    Atom { kind: 0, x: -116.2, y: -34.7, z: 144.0 }, // idx 8
    Atom { kind: 0, x: 181.4, y: 98.6, z: 33.1 }, // idx 9
    Atom { kind: 0, x: 181.7, y: 80.6, z: -144.0 }, // idx 10
    Atom { kind: 0, x: 258.5, y: -43.3, z: -41.9 }, // idx 11
];

static METHANOATEETHYLE_BONDS: &[Bond] = &[
    Bond { kind: 0, a1: 1, a2: 2 },
    Bond { kind: 0, a1: 1, a2: 6 },
    Bond { kind: 0, a1: 1, a2: 7 },
    Bond { kind: 0, a1: 1, a2: 5 },
    Bond { kind: 0, a1: 2, a2: 3 },
    Bond { kind: 0, a1: 3, a2: 8 },
    Bond { kind: 1, a1: 3, a2: 4 },
    Bond { kind: 0, a1: 5, a2: 9 },
    Bond { kind: 0, a1: 5, a2: 10 },
    Bond { kind: 0, a1: 5, a2: 11 },
];

pub const MOLECULES: &[Molecule] = &[
    Molecule { name: "Eau", atoms: EAU_ATOMS, bonds: EAU_BONDS },
    Molecule { name: "Dioxyde de carbone", atoms: CO2_ATOMS, bonds: CO2_BONDS },
    Molecule { name: "Dioxygene", atoms: DIOXYGENE_ATOMS, bonds: DIOXYGENE_BONDS },
    Molecule { name: "Dioxyde de soufre", atoms: SO2_ATOMS, bonds: SO2_BONDS },
    Molecule { name: "Ammoniac", atoms: NH3_ATOMS, bonds: NH3_BONDS },
    Molecule { name: "Méthane", atoms: METHANE_ATOMS, bonds: METHANE_BONDS },
    Molecule { name: "Ethane", atoms: ETHANE_ATOMS, bonds: ETHANE_BONDS },
    Molecule { name: "Propène", atoms: PROPENE_ATOMS, bonds: PROPENE_BONDS },
    Molecule { name: "Méthylpropane", atoms: METHYLPROPANE_ATOMS, bonds: METHYLPROPANE_BONDS },
    Molecule { name: "But-1-ène", atoms: BUT1ENE_ATOMS, bonds: BUT1ENE_BONDS },
    Molecule { name: "(E)-but-2-ène", atoms: EBUT2ENE_ATOMS, bonds: EBUT2ENE_BONDS },
    Molecule { name: "(Z)-but-2-ène", atoms: ZBUT2ENE_ATOMS, bonds: ZBUT2ENE_BONDS },
    Molecule { name: "Cyclohexane", atoms: CYCLOHEXANE_ATOMS, bonds: CYCLOHEXANE_BONDS },
    Molecule { name: "Méthanol", atoms: METHANOL_ATOMS, bonds: METHANOL_BONDS },
    Molecule { name: "Ethanol", atoms: ETHANOL_ATOMS, bonds: ETHANOL_BONDS },
    Molecule { name: "Propan-1-ol", atoms: PROPAN1OL_ATOMS, bonds: PROPAN1OL_BONDS },
    Molecule { name: "Propan-2-ol", atoms: PROPAN2OL_ATOMS, bonds: PROPAN2OL_BONDS },
    Molecule { name: "2-méthylbutan-2-ol", atoms: METH2BUTAN2OL_ATOMS, bonds: METH2BUTAN2OL_BONDS },
    Molecule { name: "2-méthylpropan-2-ol", atoms: METH2PROPAN2OL_ATOMS, bonds: METH2PROPAN2OL_BONDS },
    Molecule { name: "2-methylpropan-1-ol", atoms: METH2PROPAN1OL_ATOMS, bonds: METH2PROPAN1OL_BONDS },
    Molecule { name: "Méthanal", atoms: METHANAL_ATOMS, bonds: METHANAL_BONDS },
    Molecule { name: "Ethanal", atoms: ETHANAL_ATOMS, bonds: ETHANAL_BONDS },
    Molecule { name: "Propanal", atoms: PROPANAL_ATOMS, bonds: PROPANAL_BONDS },
    Molecule { name: "Propanone", atoms: PROPANONE_ATOMS, bonds: PROPANONE_BONDS },
    Molecule { name: "Butanone", atoms: BUTANONE_ATOMS, bonds: BUTANONE_BONDS },
    Molecule { name: "Acide méthanoïque", atoms: ACIDEMETHANOIQUE_ATOMS, bonds: ACIDEMETHANOIQUE_BONDS },
    Molecule { name: "Acide éthanoïque", atoms: ACIDEETHANOIQUE_ATOMS, bonds: ACIDEETHANOIQUE_BONDS },
    Molecule { name: "Acide propanoïque", atoms: ACIDEPROPANOIQUE_ATOMS, bonds: ACIDEPROPANOIQUE_BONDS },
    Molecule { name: "Méthanoate de méthyle", atoms: METHANOATEMETHYLE_ATOMS, bonds: METHANOATEMETHYLE_BONDS },
    Molecule { name: "Ethanoate de méthyle", atoms: ETHANOATEMETHYLE_ATOMS, bonds: ETHANOATEMETHYLE_BONDS },
    Molecule { name: "Méthanoate d\'éthyle", atoms: METHANOATEETHYLE_ATOMS, bonds: METHANOATEETHYLE_BONDS },
];
pub const MOLECULE_COUNT: usize = 31;

pub const MOLECULE_NAMES: &[&str] = &[
    "Eau",
    "Dioxyde de carbone",
    "Dioxygene",
    "Dioxyde de soufre",
    "Ammoniac",
    "Méthane",
    "Ethane",
    "Propène",
    "Méthylpropane",
    "But-1-ène",
    "(E)-but-2-ène",
    "(Z)-but-2-ène",
    "Cyclohexane",
    "Méthanol",
    "Ethanol",
    "Propan-1-ol",
    "Propan-2-ol",
    "2-méthylbutan-2-ol",
    "2-méthylpropan-2-ol",
    "2-methylpropan-1-ol",
    "Méthanal",
    "Ethanal",
    "Propanal",
    "Propanone",
    "Butanone",
    "Acide méthanoïque",
    "Acide éthanoïque",
    "Acide propanoïque",
    "Méthanoate de méthyle",
    "Ethanoate de méthyle",
    "Méthanoate d\'éthyle",
];