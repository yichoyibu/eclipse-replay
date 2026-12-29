use super::*;
use windows::Foundation::Numerics::Matrix3x2;

pub(super) fn gallery_path() -> Option<std::path::PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .parent()?
            .parent()?
            .parent()?
            .join("Gallery"),
    )
}
pub(super) fn logo_mode() -> u8 {
    gallery_path()
        .and_then(|d| std::fs::read_to_string(d.join("logo-mode.txt")).ok())
        .and_then(|s| s.trim_matches('\u{feff}').trim().parse().ok())
        .unwrap_or_default()
}
pub(super) fn tone(a: u32, b: u32, t: f32) -> u32 {
    let v =
        |k: u32| (((a >> k) & 255) as f32 * (1. - t) + ((b >> k) & 255) as f32 * t).round() as u32;
    (v(16) << 16) | (v(8) << 8) | v(0)
}

// All icons share a 24-unit optical grid. Filled figures and counters are
// tessellated by Direct2D, independent of the display scale.
const SHAPES:&[(&str,&str)]=&[
 ("replay","M 5.3 5.1 L 5.3 1.4 C 5.3 0.6 6.1 0.4 6.7 0.8 L 13.7 5.2 C 14.3 5.6 14.2 6.3 13.6 6.6 L 6.6 10.1 C 5.9 10.5 5.3 10.2 5.3 9.5 L 5.3 9 C 2.2 14.6 6.6 20.1 12 20.1 C 19.8 20.1 22.2 10.6 16.3 6.7 L 17.9 3.8 C 26.8 9.2 23.1 23.3 12 23.3 C 1.7 23.3 -2.7 11 5.3 5.1 Z"),
 ("gallery","M 4 3 L 20 3 C 22 3 23 4 23 6 L 23 18 C 23 20 22 21 20 21 L 4 21 C 2 21 1 20 1 18 L 1 6 C 1 4 2 3 4 3 Z M 4 17.9 L 8.3 12.7 C 8.7 12.2 9.4 12.2 9.9 12.7 L 12 15 L 16.2 9.6 C 16.6 9.1 17.3 9.1 17.7 9.6 L 21 14.1 L 21 18 L 4 18 Z M 9.5 8.2 C 9.5 11 5.3 11 5.3 8.2 C 5.3 5.4 9.5 5.4 9.5 8.2 Z"),
 ("mic","M 7.7 5.3 C 7.7 -0.5 16.3 -0.5 16.3 5.3 L 16.3 11 C 16.3 16.8 7.7 16.8 7.7 11 Z M 3.2 10.5 L 5.7 10.5 C 5.7 19.9 18.3 19.9 18.3 10.5 L 20.8 10.5 C 20.8 16 17.2 19 13.3 19.6 L 13.3 21 L 16.5 21 L 16.5 23 L 7.5 23 L 7.5 21 L 10.7 21 L 10.7 19.6 C 6.8 19 3.2 16 3.2 10.5 Z"),
 ("mute","M 7.7 9.6 L 7.7 5.3 C 7.7 -0.5 16.3 -0.5 16.3 5.3 L 16.3 11 C 16.3 13 15.4 14.1 14.3 14.6 Z M 18.3 10.5 L 20.8 10.5 C 20.8 13.1 20.1 15.2 18.9 16.6 L 17.1 14.9 C 17.9 13.9 18.3 12.3 18.3 10.5 Z M 3.2 10.5 L 5.7 10.5 C 5.7 15.7 9.3 18.1 13.6 17.1 L 2 5.5 L 3.7 3.8 L 22.6 22.2 L 20.8 24 L 15.6 18.9 L 13.3 19.6 L 13.3 21 L 16.5 21 L 16.5 23 L 7.5 23 L 7.5 21 L 10.7 21 L 10.7 19.6 C 6.8 19 3.2 16 3.2 10.5 Z"),
 ("sound","M 2 8 L 6 8 L 11 3 C 12 2 13 2.4 13 3.6 L 13 20.4 C 13 21.6 12 22 11 21 L 6 16 L 2 16 Z M 15 9 L 16.8 7.4 C 19.8 10.6 19.8 13.4 16.8 16.6 L 15 15 C 17 12.7 17 11.3 15 9 Z M 18 5.7 L 19.7 4 C 24.7 8.8 24.7 15.2 19.7 20 L 18 18.3 C 22.1 14 22.1 10 18 5.7 Z"),
 ("folder","M 1 6 C 1 4 2 3 4 3 L 9 3 L 12 6 L 20 6 C 22 6 23 7 23 9 L 23 18 C 23 20 22 21 20 21 L 4 21 C 2 21 1 20 1 18 Z M 3 8 L 3 10 L 21 10 L 21 8 Z"),
 ("bell","M 5 10 C 5 6 6.9 3.6 10.2 3 C 10.2 0.2 13.8 0.2 13.8 3 C 17.1 3.6 19 6 19 10 L 19 13 L 21.5 16.9 C 22 17.9 21.6 19 20.5 19 L 3.5 19 C 2.4 19 2 17.9 2.5 16.9 L 5 13 Z M 8.7 20.3 L 15.3 20.3 C 14.8 24.2 9.2 24.2 8.7 20.3 Z"),
 ("codec","M 4 2 L 20 2 C 21.5 2 22 2.6 22 4 L 22 20 C 22 21.4 21.5 22 20 22 L 4 22 C 2.5 22 2 21.4 2 20 L 2 4 C 2 2.6 2.5 2 4 2 Z M 10 8 L 16 12 L 10 16 Z M 4 5 L 6 5 L 6 8 L 4 8 Z M 4 11 L 6 11 L 6 14 L 4 14 Z M 4 17 L 6 17 L 6 20 L 4 20 Z M 18 5 L 20 5 L 20 8 L 18 8 Z M 18 11 L 20 11 L 20 14 L 18 14 Z M 18 17 L 20 17 L 20 20 L 18 20 Z"),
 ("save","M 9 2 L 15 2 L 15 10 L 21 10 L 12 18 L 3 10 L 9 10 Z M 2 16 L 5 16 L 5 19 L 19 19 L 19 16 L 22 16 L 22 22 L 2 22 Z"),
 ("down","M 3 8 L 5 6 L 12 12.9 L 19 6 L 21 8 L 12 17 Z"),
 ("up","M 3 16 L 5 18 L 12 11.1 L 19 18 L 21 16 L 12 7 Z"),
 ("check","M 2 12 L 4.5 9.5 L 9.5 14.5 L 19.5 4.5 L 22 7 L 9.5 19.5 Z"),
 ("close","M 3 5 L 5 3 L 12 10 L 19 3 L 21 5 L 14 12 L 21 19 L 19 21 L 12 14 L 5 21 L 3 19 L 10 12 Z"),
 ("keys","M 3 4 L 21 4 C 22.4 4 23 5 23 6 L 23 18 C 23 19 22.4 20 21 20 L 3 20 C 1.6 20 1 19 1 18 L 1 6 C 1 5 1.6 4 3 4 Z M 4 7 L 6.5 7 L 6.5 9.5 L 4 9.5 Z M 8.5 7 L 11 7 L 11 9.5 L 8.5 9.5 Z M 13 7 L 15.5 7 L 15.5 9.5 L 13 9.5 Z M 17.5 7 L 20 7 L 20 9.5 L 17.5 9.5 Z M 5.5 11 L 8 11 L 8 13.5 L 5.5 13.5 Z M 10.75 11 L 13.25 11 L 13.25 13.5 L 10.75 13.5 Z M 16 11 L 18.5 11 L 18.5 13.5 L 16 13.5 Z M 7 15.3 L 17 15.3 L 17 17.5 L 7 17.5 Z"),
];

pub(super) unsafe fn glyphs(f: &ID2D1Factory) -> Result<HashMap<&'static str, ID2D1PathGeometry>> {
    let mut shapes = HashMap::new();
    for &(id, path) in SHAPES {
        let geo = f.CreatePathGeometry()?;
        let sink = geo.Open()?;
        let mut words = path.split_whitespace();
        while let Some(op) = words.next() {
            let mut num = || words.next().unwrap().parse::<f32>().unwrap();
            let mut pt = || D2D_POINT_2F { x: num(), y: num() };
            match op {
                "M" => sink.BeginFigure(pt(), D2D1_FIGURE_BEGIN_FILLED),
                "C" => sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                    point1: pt(),
                    point2: pt(),
                    point3: pt(),
                }),
                "L" => sink.AddLine(pt()),
                "Z" => sink.EndFigure(D2D1_FIGURE_END_CLOSED),
                _ => unreachable!(),
            }
        }
        sink.Close()?;
        shapes.insert(id, geo);
    }
    let gear = f.CreatePathGeometry()?;
    let sink = gear.Open()?;
    for (i, (a, r)) in (0..8)
        .flat_map(|i| {
            [
                (0., 8.5),
                (0.16, 8.5),
                (0.28, 11.1),
                (0.72, 11.1),
                (0.84, 8.5),
            ]
            .map(move |(offset, r)| ((i as f32 + offset - 0.5) * std::f32::consts::FRAC_PI_4, r))
        })
        .enumerate()
    {
        let point = D2D_POINT_2F {
            x: 12. + r * a.cos(),
            y: 12. + r * a.sin(),
        };
        if i == 0 {
            sink.BeginFigure(point, D2D1_FIGURE_BEGIN_FILLED)
        } else {
            sink.AddLine(point)
        }
    }
    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
    for i in 0..40 {
        let a = i as f32 * std::f32::consts::TAU / 40.;
        let pt = D2D_POINT_2F {
            x: 12. + 3.9 * a.cos(),
            y: 12. + 3.9 * a.sin(),
        };
        if i == 0 {
            sink.BeginFigure(pt, D2D1_FIGURE_BEGIN_FILLED)
        } else {
            sink.AddLine(pt)
        }
    }
    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
    sink.Close()?;
    shapes.insert("gear", gear);
    Ok(shapes)
}

impl Paint {
    pub(super) unsafe fn rounded(&self, b: Box2, r: f32, c: u32) {
        self.brush.SetColor(&rgb(c));
        self.rt.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: b.rect(),
                radiusX: r,
                radiusY: r,
            },
            &self.brush,
        );
    }
    pub(super) unsafe fn left(&self, b: Box2, s: &str, sz: u32, c: u32) {
        self.aligned(b, s, sz, c, DWRITE_TEXT_ALIGNMENT_LEADING);
    }
    pub(super) unsafe fn aligned(
        &self,
        b: Box2,
        s: &str,
        sz: u32,
        c: u32,
        alignment: DWRITE_TEXT_ALIGNMENT,
    ) {
        let Some(font) = self.fonts.get(&sz) else {
            return;
        };
        let _ = font.SetTextAlignment(alignment);
        self.text(b, s, sz, c);
        let _ = font.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
    }
    unsafe fn disk(&self, x: f32, y: f32, r: f32, c: u32) {
        self.brush.SetColor(&rgb(c));
        self.rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x, y },
                radiusX: r,
                radiusY: r,
            },
            &self.brush,
        );
    }
    pub(super) unsafe fn symbol(&self, id: &str, x: f32, y: f32, size: f32, c: u32) {
        let q = size / 24.;
        let mut old = Matrix3x2::default();
        self.rt.GetTransform(&mut old);
        self.rt.SetTransform(&Matrix3x2 {
            M11: q,
            M12: 0.,
            M21: 0.,
            M22: q,
            M31: x - size * 0.5,
            M32: y - size * 0.5,
        });
        match id {
            "pitch" => {
                for (i, h) in [7., 13., 21., 10., 16., 7.].iter().enumerate() {
                    self.rounded(Box2(1. + i as f32 * 3.9, 12. - h / 2., 2.6, *h), 1.3, c)
                }
            }
            "interface" => {
                for (x, y, w, h) in [
                    (2., 2., 9., 8.),
                    (13., 2., 9., 13.),
                    (2., 12., 9., 10.),
                    (13., 17., 9., 5.),
                ] {
                    self.rounded(Box2(x, y, w, h), 1.8, c)
                }
            }
            "record" => self.disk(12., 12., 9.2, c),
            "stop" => self.rounded(Box2(4., 4., 16., 16.), 3., c),
            _ => {
                if let Some(fig) = self.glyphs.get(id) {
                    self.brush.SetColor(&rgb(c));
                    self.rt.FillGeometry(fig, &self.brush, None);
                    if id == "replay" {
                        self.disk(12., 12.6, 4.2, c)
                    }
                }
            }
        }
        self.rt.SetTransform(&old);
    }
}
