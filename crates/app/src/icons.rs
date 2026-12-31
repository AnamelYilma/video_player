use contracts::IconId;
use windows::Foundation::Numerics::Vector2 as D2D_POINT_2F;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW,
    D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Factory, ID2D1GeometrySink, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_SMALL, D2D1_CAP_STYLE_ROUND, D2D1_ELLIPSE,
    D2D1_LINE_JOIN_ROUND, D2D1_STROKE_STYLE_PROPERTIES, D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::core::Result;

fn make_stroke_style(factory: &ID2D1Factory) -> Result<ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        dashCap: D2D1_CAP_STYLE_ROUND,
        lineJoin: D2D1_LINE_JOIN_ROUND,
        miterLimit: 2.0,
        ..Default::default()
    };
    unsafe { factory.CreateStrokeStyle(&props, None) }
}

struct Xf {
    ox: f32,
    oy: f32,
    s: f32,
}

impl Xf {
    fn pt(&self, x: f32, y: f32) -> D2D_POINT_2F {
        D2D_POINT_2F {
            x: self.ox + x * self.s,
            y: self.oy + y * self.s,
        }
    }
    fn size(&self, v: f32) -> f32 {
        v * self.s
    }
}

fn draw_poly(
    factory: &ID2D1Factory,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    stroke: &ID2D1StrokeStyle,
    xf: &Xf,
    pts: &[(f32, f32)],
    closed: bool,
    filled: bool,
    stroke_w: f32,
) {
    if pts.len() < 2 {
        return;
    }
    let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else {
        return;
    };
    let Ok(sink): Result<ID2D1GeometrySink> = (unsafe { geo.Open() }) else {
        return;
    };
    unsafe {
        sink.BeginFigure(
            xf.pt(pts[0].0, pts[0].1),
            if filled {
                D2D1_FIGURE_BEGIN_FILLED
            } else {
                D2D1_FIGURE_BEGIN_HOLLOW
            },
        );
        for p in &pts[1..] {
            sink.AddLine(xf.pt(p.0, p.1));
        }
        sink.EndFigure(if closed {
            D2D1_FIGURE_END_CLOSED
        } else {
            D2D1_FIGURE_END_OPEN
        });
        let _ = sink.Close();
        if filled {
            rt.FillGeometry(&geo, brush, None);
        }
        rt.DrawGeometry(&geo, brush, xf.size(stroke_w), stroke);
    }
}

fn draw_line(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    stroke: &ID2D1StrokeStyle,
    xf: &Xf,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    stroke_w: f32,
) {
    unsafe {
        rt.DrawLine(
            xf.pt(x1, y1),
            xf.pt(x2, y2),
            brush,
            xf.size(stroke_w),
            stroke,
        );
    }
}

fn draw_arc_open(
    factory: &ID2D1Factory,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    stroke: &ID2D1StrokeStyle,
    xf: &Xf,
    start: (f32, f32),
    end: (f32, f32),
    rx: f32,
    ry: f32,
    stroke_w: f32,
) {
    let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else {
        return;
    };
    let Ok(sink) = (unsafe { geo.Open() }) else {
        return;
    };
    unsafe {
        sink.BeginFigure(xf.pt(start.0, start.1), D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: xf.pt(end.0, end.1),
            size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F {
                width: xf.size(rx),
                height: xf.size(ry),
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        let _ = sink.Close();
        rt.DrawGeometry(&geo, brush, xf.size(stroke_w), stroke);
    }
}

/// Draws one of the 16 exact `design/icons/*.svg` icons centered inside `(cx, cy)` with `size` pixels.
pub fn draw_icon(
    factory: &ID2D1Factory,
    rt: &ID2D1RenderTarget,
    color: D2D1_COLOR_F,
    icon: IconId,
    cx: f32,
    cy: f32,
    size: f32,
) {
    let Ok(brush) = (unsafe { rt.CreateSolidColorBrush(&color, None) }) else {
        return;
    };
    let Ok(stroke) = make_stroke_style(factory) else {
        return;
    };
    let s = size / 24.0;
    let xf = Xf {
        ox: cx - size * 0.5,
        oy: cy - size * 0.5,
        s,
    };
    let w = 1.75;

    match icon {
        IconId::Back => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(14.5, 6.0), (8.5, 12.0), (14.5, 18.0)],
                false,
                false,
                w,
            );
        }
        IconId::ChevronRight => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(9.5, 6.0), (15.5, 12.0), (9.5, 18.0)],
                false,
                false,
                w,
            );
        }
        IconId::Down => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(6.0, 9.5), (12.0, 15.5), (18.0, 9.5)],
                false,
                false,
                w,
            );
        }
        IconId::Close => {
            draw_line(rt, &brush, &stroke, &xf, 6.5, 6.5, 17.5, 17.5, w);
            draw_line(rt, &brush, &stroke, &xf, 17.5, 6.5, 6.5, 17.5, w);
        }
        IconId::Plus => {
            draw_line(rt, &brush, &stroke, &xf, 12.0, 6.0, 12.0, 18.0, w);
            draw_line(rt, &brush, &stroke, &xf, 6.0, 12.0, 18.0, 12.0, w);
        }
        IconId::Up => {
            draw_line(rt, &brush, &stroke, &xf, 12.0, 18.0, 12.0, 6.0, w);
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(7.0, 11.0), (12.0, 6.0), (17.0, 11.0)],
                false,
                false,
                w,
            );
        }
        IconId::Play => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(8.0, 5.5), (8.0, 18.5), (18.5, 12.0)],
                true,
                true,
                w,
            );
        }
        IconId::Pause => {
            draw_line(rt, &brush, &stroke, &xf, 8.5, 6.5, 8.5, 17.5, 3.5);
            draw_line(rt, &brush, &stroke, &xf, 15.5, 6.5, 15.5, 17.5, 3.5);
        }
        IconId::Next => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(6.0, 6.5), (6.0, 17.5), (14.5, 12.0)],
                true,
                true,
                w,
            );
            draw_line(rt, &brush, &stroke, &xf, 17.5, 6.5, 17.5, 17.5, w);
        }
        IconId::Playlist => {
            draw_line(rt, &brush, &stroke, &xf, 4.0, 7.0, 20.0, 7.0, w);
            draw_line(rt, &brush, &stroke, &xf, 4.0, 12.0, 20.0, 12.0, w);
            draw_line(rt, &brush, &stroke, &xf, 4.0, 17.0, 13.0, 17.0, w);
        }
        IconId::More => {
            for cx_i in [5.5_f32, 12.0, 18.5] {
                let ell = D2D1_ELLIPSE {
                    point: xf.pt(cx_i, 12.0),
                    radiusX: xf.size(1.6),
                    radiusY: xf.size(1.6),
                };
                unsafe { rt.FillEllipse(&ell, &brush) };
            }
        }
        IconId::Volume => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[
                    (4.0, 10.0),
                    (4.0, 14.0),
                    (7.0, 14.0),
                    (11.0, 17.5),
                    (11.0, 6.5),
                    (7.0, 10.0),
                ],
                true,
                true,
                w,
            );
            draw_arc_open(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                (15.0, 9.5),
                (15.0, 14.5),
                4.0,
                4.0,
                w,
            );
            draw_arc_open(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                (17.5, 7.0),
                (17.5, 17.0),
                7.5,
                7.5,
                w,
            );
        }
        IconId::Mute => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[
                    (4.0, 10.0),
                    (4.0, 14.0),
                    (7.0, 14.0),
                    (11.0, 17.5),
                    (11.0, 6.5),
                    (7.0, 10.0),
                ],
                true,
                true,
                w,
            );
            draw_line(rt, &brush, &stroke, &xf, 16.0, 10.0, 20.0, 14.0, w);
            draw_line(rt, &brush, &stroke, &xf, 20.0, 10.0, 16.0, 14.0, w);
        }
        IconId::Fullscreen => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(4.0, 9.0), (4.0, 4.0), (9.0, 4.0)],
                false,
                false,
                w,
            );
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(15.0, 4.0), (20.0, 4.0), (20.0, 9.0)],
                false,
                false,
                w,
            );
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(20.0, 15.0), (20.0, 20.0), (15.0, 20.0)],
                false,
                false,
                w,
            );
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(9.0, 20.0), (4.0, 20.0), (4.0, 15.0)],
                false,
                false,
                w,
            );
        }
        IconId::Popup => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[
                    (20.0, 11.0),
                    (20.0, 5.0),
                    (4.0, 5.0),
                    (4.0, 19.0),
                    (10.0, 19.0),
                ],
                false,
                false,
                w,
            );
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(14.0, 14.0), (20.0, 14.0), (20.0, 19.0), (14.0, 19.0)],
                true,
                true,
                w,
            );
        }
        IconId::Window => {
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(4.0, 5.0), (20.0, 5.0), (20.0, 17.0), (4.0, 17.0)],
                true,
                false,
                w,
            );
            draw_line(rt, &brush, &stroke, &xf, 15.0, 9.0, 10.0, 14.0, w);
            draw_poly(
                factory,
                rt,
                &brush,
                &stroke,
                &xf,
                &[(10.0, 10.5), (10.0, 14.0), (13.5, 14.0)],
                false,
                false,
                w,
            );
        }
    }
}
