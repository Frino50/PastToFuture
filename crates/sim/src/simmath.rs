#![allow(clippy::approx_constant, clippy::excessive_precision)]
//! Fonctions mathématiques de la simulation (sin, cos, atan2), d'après fdlibm. Celles de la
//! bibliothèque standard dépendent de la plateforme (bibliothèque C de Windows, de Linux, `libm`
//! en WebAssembly) et peuvent différer au dernier bit : celles-ci donnent les mêmes bits partout,
//! donc la même bataille sur PC et sur le web, et des batailles de référence valables sur toute
//! machine.

/// 32 bits de poids fort de x.
fn high(x: f64) -> i32 {
    (x.to_bits() >> 32) as i32
}
/// 32 bits de poids faible de x.
fn low(x: f64) -> u32 {
    x.to_bits() as u32
}
/// Exposant brut (11 bits) de x.
fn exponent(x: f64) -> i32 {
    ((high(x) as u32 >> 20) & 0x7ff) as i32
}

const S1: f64 = -1.66666666666666324348e-01;
const S2: f64 = 8.33333333332248946124e-03;
const S3: f64 = -1.98412698298579493134e-04;
const S4: f64 = 2.75573137070700676789e-06;
const S5: f64 = -2.50507602534068634195e-08;
const S6: f64 = 1.58969099521155010221e-10;
const C1: f64 = 4.16666666666666019037e-02;
const C2: f64 = -1.38888888888741095749e-03;
const C3: f64 = 2.48015872894767294178e-05;
const C4: f64 = -2.75573143513906633035e-07;
const C5: f64 = 2.08757232129817482790e-09;
const C6: f64 = -1.13596475577881948265e-11;

fn kernel_sin(x: f64, y: f64, iy: bool) -> f64 {
    let z = x * x;
    let w = z * z;
    let r = S2 + z * (S3 + z * S4) + z * w * (S5 + z * S6);
    let v = z * x;
    if iy {
        x - ((z * (0.5 * y - v * r) - y) - v * S1)
    } else {
        x + v * (S1 + z * r)
    }
}

fn kernel_cos(x: f64, y: f64) -> f64 {
    let z = x * x;
    let w = z * z;
    let r = z * (C1 + z * (C2 + z * C3)) + w * w * (C4 + z * (C5 + z * C6));
    let hz = 0.5 * z;
    let v = 1.0 - hz;
    v + (((1.0 - v) - hz) + (z * r - x * y))
}

const TOINT: f64 = 1.5 / 2.220446049250313e-16;
const PIO4: f64 = 0.7853981633974483;
const INVPIO2: f64 = 6.36619772367581382433e-01;
const PIO2_1: f64 = 1.57079632673412561417e+00;
const PIO2_1T: f64 = 6.07710050650619224932e-11;
const PIO2_2: f64 = 6.07710050630396597660e-11;
const PIO2_2T: f64 = 2.02226624879595063154e-21;
const PIO2_3: f64 = 2.02226624871116645580e-21;
const PIO2_3T: f64 = 8.47842766036889956997e-32;

/// x − n·π/2 dans [-π/4, π/4] (parties haute et basse), et n.
fn rem_pio2(x: f64) -> (i32, f64, f64) {
    let mut f = x * INVPIO2 + TOINT - TOINT;
    let mut n = f as i32;
    let mut r = x - f * PIO2_1;
    let mut w = f * PIO2_1T;
    if r - w < -PIO4 {
        n -= 1;
        f -= 1.0;
        r = x - f * PIO2_1;
        w = f * PIO2_1T;
    } else if r - w > PIO4 {
        n += 1;
        f += 1.0;
        r = x - f * PIO2_1;
        w = f * PIO2_1T;
    }
    let mut y0 = r - w;
    let ex = exponent(x);
    if ex - exponent(y0) > 16 {
        let mut t = r;
        w = f * PIO2_2;
        r = t - w;
        w = f * PIO2_2T - ((t - r) - w);
        y0 = r - w;
        if ex - exponent(y0) > 49 {
            t = r;
            w = f * PIO2_3;
            r = t - w;
            w = f * PIO2_3T - ((t - r) - w);
            y0 = r - w;
        }
    }
    (n, y0, (r - y0) - w)
}

pub fn sin(x: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix <= 0x3fe9_21fb {
        return if ix < 0x3e50_0000 { x } else { kernel_sin(x, 0.0, false) };
    }
    if ix >= 0x7ff0_0000 {
        return f64::NAN;
    }
    let (n, a, b) = rem_pio2(x);
    match n & 3 {
        0 => kernel_sin(a, b, true),
        1 => kernel_cos(a, b),
        2 => -kernel_sin(a, b, true),
        _ => -kernel_cos(a, b),
    }
}

pub fn cos(x: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix <= 0x3fe9_21fb {
        return if ix < 0x3e46_a09e { 1.0 } else { kernel_cos(x, 0.0) };
    }
    if ix >= 0x7ff0_0000 {
        return f64::NAN;
    }
    let (n, a, b) = rem_pio2(x);
    match n & 3 {
        0 => kernel_cos(a, b),
        1 => -kernel_sin(a, b, true),
        2 => -kernel_cos(a, b),
        _ => kernel_sin(a, b, true),
    }
}

const ATANHI: [f64; 4] = [
    4.63647609000806093515e-01,
    7.85398163397448278999e-01,
    9.82793723247329054082e-01,
    1.57079632679489655800e+00,
];
const ATANLO: [f64; 4] = [
    2.26987774529616870924e-17,
    3.06161699786838301793e-17,
    1.39033110312309984516e-17,
    6.12323399573676603587e-17,
];
const AT: [f64; 11] = [
    3.33333333333329318027e-01,
    -1.99999999998764832476e-01,
    1.42857142725034663711e-01,
    -1.11111104054623557880e-01,
    9.09088713343650656196e-02,
    -7.69187620504482999495e-02,
    6.66107313738753120669e-02,
    -5.83357013379057348645e-02,
    4.97687799461593236017e-02,
    -3.65315727442169155270e-02,
    1.62858201153657823623e-02,
];

pub fn atan(mut x: f64) -> f64 {
    let hx = high(x);
    let ix = hx & 0x7fff_ffff;
    let negative = hx < 0;
    if ix >= 0x4410_0000 {
        if x.is_nan() {
            return x;
        }
        return if negative { -ATANHI[3] } else { ATANHI[3] };
    }
    let id: i32;
    if ix < 0x3fdc_0000 {
        if ix < 0x3e40_0000 {
            return x;
        }
        id = -1;
    } else {
        x = x.abs();
        if ix < 0x3ff3_0000 {
            if ix < 0x3fe6_0000 {
                id = 0;
                x = (2.0 * x - 1.0) / (2.0 + x);
            } else {
                id = 1;
                x = (x - 1.0) / (x + 1.0);
            }
        } else if ix < 0x4003_8000 {
            id = 2;
            x = (x - 1.5) / (1.0 + 1.5 * x);
        } else {
            id = 3;
            x = -1.0 / x;
        }
    }
    let z = x * x;
    let w = z * z;
    let s1 = z * (AT[0] + w * (AT[2] + w * (AT[4] + w * (AT[6] + w * (AT[8] + w * AT[10])))));
    let s2 = w * (AT[1] + w * (AT[3] + w * (AT[5] + w * (AT[7] + w * AT[9]))));
    if id < 0 {
        return x - x * (s1 + s2);
    }
    let id = id as usize;
    let r = ATANHI[id] - ((x * (s1 + s2) - ATANLO[id]) - x);
    if negative {
        -r
    } else {
        r
    }
}

const PI: f64 = 3.1415926535897931160e+00;
const PI_LO: f64 = 1.2246467991473531772e-16;

pub fn atan2(y: f64, x: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return x + y;
    }
    let (hx, lx, hy, ly) = (high(x), low(x), high(y), low(y));
    if hx == 0x3ff0_0000 && lx == 0 {
        return atan(y);
    }
    let m = (if hy < 0 { 1 } else { 0 }) | (if hx < 0 { 2 } else { 0 });
    let ix = hx & 0x7fff_ffff;
    let iy = hy & 0x7fff_ffff;
    if (iy as u32 | ly) == 0 {
        return match m {
            0 | 1 => y,
            2 => PI,
            _ => -PI,
        };
    }
    if (ix as u32 | lx) == 0 {
        return if m & 1 != 0 { -PI / 2.0 } else { PI / 2.0 };
    }
    if ix == 0x7ff0_0000 {
        if iy == 0x7ff0_0000 {
            return [PI / 4.0, -PI / 4.0, 3.0 * PI / 4.0, -3.0 * PI / 4.0][m];
        }
        return [0.0, -0.0, PI, -PI][m];
    }
    if ix + (64 << 20) < iy || iy == 0x7ff0_0000 {
        return if m & 1 != 0 { -PI / 2.0 } else { PI / 2.0 };
    }
    let z = if m & 2 != 0 && iy + (64 << 20) < ix {
        0.0
    } else {
        atan((y / x).abs())
    };
    match m {
        0 => z,
        1 => -z,
        2 => PI - (z - PI_LO),
        _ => (z - PI_LO) - PI,
    }
}

/// 0,98^(22/30) : frottement par pas de simulation (0,98 par image Flash de 1/30 s).
pub const DRAG_98: f64 = 0.9852938881579233;
/// 0,3^(22/30) : frottement du recul (0,3 par image Flash).
pub const DRAG_30: f64 = 0.41357624595861614;

#[cfg(test)]
mod tests {
    use super::*;

    /// Au plus un écart d'arrondi avec la bibliothèque standard, sur 200 000 entrées.
    #[test]
    fn close_to_std() {
        let mut s = 7u64;
        let mut r = || {
            s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        for k in 0..200_000 {
            let a = (r() - 0.5) * if k % 2 == 1 { 7.0 } else { 1e4 };
            let y = (r() - 0.5) * 1000.0;
            let x = (r() - 0.5) * if k % 3 != 0 { 1000.0 } else { 1e-3 };
            assert!((sin(a) - a.sin()).abs() <= 2e-16, "sin({a})");
            assert!((cos(a) - a.cos()).abs() <= 2e-16, "cos({a})");
            assert!((atan2(y, x) - y.atan2(x)).abs() <= 5e-16, "atan2({y}, {x})");
        }
    }

    #[test]
    fn atan2_special_cases() {
        use std::f64::consts::PI;
        assert_eq!(atan2(0.0, 0.0), 0.0);
        assert_eq!(atan2(0.0, -1.0), PI);
        assert_eq!(atan2(-0.0, -1.0), -PI);
        assert_eq!(atan2(1.0, 0.0), PI / 2.0);
        assert_eq!(atan2(-1.0, 0.0), -PI / 2.0);
        assert_eq!(atan2(1.0, -1e30), PI);
        assert!((atan2(3.0, -3.0) - 3.0 * PI / 4.0).abs() < 1e-15);
        assert!(atan2(f64::NAN, 1.0).is_nan());
    }

    #[test]
    fn drag_constants() {
        assert!((DRAG_98 - 0.98f64.powf(22.0 / 30.0)).abs() < 1e-15);
        assert!((DRAG_30 - 0.3f64.powf(22.0 / 30.0)).abs() < 1e-15);
    }
}
