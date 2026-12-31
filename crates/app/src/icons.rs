use contracts::IconId;
use windows::Foundation::Numerics::Vector2 as D2D_POINT_2F;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_SIZE_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_SMALL, D2D1_ELLIPSE, D2D1_SWEEP_DIRECTION_CLOCKWISE,
    ID2D1Factory, ID2D1GeometrySink, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
};
use windows::core::Result;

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

#[allow(clippy::too_many_arguments)]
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

#[allow(clippy::too_many_arguments)]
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

#[allow(clippy::too_many_arguments)]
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
            size: D2D_SIZE_F {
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

/// Draws a rounded corner bracket path: line from `a` to corner-start `b`, arc `r=2` to `c`, line to `d`.
#[allow(clippy::too_many_arguments)]
fn draw_corner_bracket(
    factory: &ID2D1Factory,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    stroke: &ID2D1StrokeStyle,
    xf: &Xf,
    a: (f32, f32),
    b: (f32, f32),
    c: (f32, f32),
    d: (f32, f32),
    stroke_w: f32,
) {
    let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else {
        return;
    };
    let Ok(sink) = (unsafe { geo.Open() }) else {
        return;
    };
    unsafe {
        sink.BeginFigure(xf.pt(a.0, a.1), D2D1_FIGURE_BEGIN_HOLLOW);
        sink.AddLine(xf.pt(b.0, b.1));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: xf.pt(c.0, c.1),
            size: D2D_SIZE_F {
                width: xf.size(2.0),
                height: xf.size(2.0),
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.AddLine(xf.pt(d.0, d.1));
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        let _ = sink.Close();
        rt.DrawGeometry(&geo, brush, xf.size(stroke_w), stroke);
    }
}

/// Draws one of the 16 exact `design/icons/*.svg` icons centered at `(cx, cy)` using cached brush/stroke.
#[allow(clippy::too_many_arguments)]
pub fn draw_icon(
    factory: &ID2D1Factory,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    stroke: &ID2D1StrokeStyle,
    icon: IconId,
    cx: f32,
    cy: f32,
    size: f32,
) {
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
                brush,
                stroke,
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
                brush,
                stroke,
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
                brush,
                stroke,
                &xf,
                &[(6.0, 9.5), (12.0, 15.5), (18.0, 9.5)],
                false,
                false,
                w,
            );
        }
        IconId::Close => {
            draw_line(rt, brush, stroke, &xf, 6.5, 6.5, 17.5, 17.5, w);
            draw_line(rt, brush, stroke, &xf, 17.5, 6.5, 6.5, 17.5, w);
        }
        IconId::Plus => {
            draw_line(rt, brush, stroke, &xf, 12.0, 6.0, 12.0, 18.0, w);
            draw_line(rt, brush, stroke, &xf, 6.0, 12.0, 18.0, 12.0, w);
        }
        IconId::Up => {
            draw_line(rt, brush, stroke, &xf, 12.0, 18.0, 12.0, 6.0, w);
            draw_poly(
                factory,
                rt,
                brush,
                stroke,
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
                brush,
                stroke,
                &xf,
                &[(8.0, 5.5), (8.0, 18.5), (18.5, 12.0)],
                true,
                true,
                w,
            );
        }
        IconId::Pause => {
            draw_line(rt, brush, stroke, &xf, 8.5, 6.5, 8.5, 17.5, 3.5);
            draw_line(rt, brush, stroke, &xf, 15.5, 6.5, 15.5, 17.5, 3.5);
        }
        IconId::Next => {
            draw_poly(
                factory,
                rt,
                brush,
                stroke,
                &xf,
                &[(6.0, 6.5), (6.0, 17.5), (14.5, 12.0)],
                true,
                true,
                w,
            );
            draw_line(rt, brush, stroke, &xf, 17.5, 6.5, 17.5, 17.5, w);
        }
        IconId::Playlist => {
            draw_line(rt, brush, stroke, &xf, 4.0, 7.0, 20.0, 7.0, w);
            draw_line(rt, brush, stroke, &xf, 4.0, 12.0, 20.0, 12.0, w);
            draw_line(rt, brush, stroke, &xf, 4.0, 17.0, 13.0, 17.0, w);
        }
        IconId::More => {
            for cx_i in [5.5_f32, 12.0, 18.5] {
                let ell = D2D1_ELLIPSE {
                    point: xf.pt(cx_i, 12.0),
                    radiusX: xf.size(1.6),
                    radiusY: xf.size(1.6),
                };
                unsafe { rt.FillEllipse(&ell, brush) };
            }
        }
        IconId::Volume => {
            draw_poly(
                factory,
                rt,
                brush,
                stroke,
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
                brush,
                stroke,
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
                brush,
                stroke,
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
                brush,
                stroke,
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
            draw_line(rt, brush, stroke, &xf, 16.0, 10.0, 20.0, 14.0, w);
            draw_line(rt, brush, stroke, &xf, 20.0, 10.0, 16.0, 14.0, w);
        }
        IconId::Fullscreen => {
            // Exact r=2 rounded corner brackets from design/icons/fullscreen.svg
            draw_corner_bracket(
                factory,
                rt,
                brush,
                stroke,
                &xf,
                (4.0, 9.0),
                (4.0, 6.0),
                (6.0, 4.0),
                (9.0, 4.0),
                w,
            );
            draw_corner_bracket(
                factory,
                rt,
                brush,
                stroke,
                &xf,
                (15.0, 4.0),
                (18.0, 4.0),
                (20.0, 6.0),
                (20.0, 9.0),
                w,
            );
            draw_corner_bracket(
                factory,
                rt,
                brush,
                stroke,
                &xf,
                (20.0, 15.0),
                (20.0, 18.0),
                (18.0, 20.0),
                (15.0, 20.0),
                w,
            );
            draw_corner_bracket(
                factory,
                rt,
                brush,
                stroke,
                &xf,
                (9.0, 20.0),
                (6.0, 20.0),
                (4.0, 18.0),
                (4.0, 15.0),
                w,
            );
        }
        IconId::Minimize => draw_line(rt, brush, stroke, &xf, 6.0, 12.0, 18.0, 12.0, w),
        IconId::Maximize => draw_poly(
            factory,
            rt,
            brush,
            stroke,
            &xf,
            &[(6.0, 6.0), (18.0, 6.0), (18.0, 18.0), (6.0, 18.0)],
            true,
            false,
            w,
        ),
        IconId::Restore => {
            for (pts, closed) in [
                (
                    &[(5.0, 9.0), (15.0, 9.0), (15.0, 19.0), (5.0, 19.0)][..],
                    true,
                ),
                (&[(9.0, 5.0), (19.0, 5.0), (19.0, 15.0)][..], false),
            ] {
                draw_poly(factory, rt, brush, stroke, &xf, pts, closed, false, w);
            }
        }
        IconId::Popup => {
            // Exact r=2 outer frame from design/icons/popup.svg
            let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else {
                return;
            };
            if let Ok(sink) = unsafe { geo.Open() } {
                unsafe {
                    sink.BeginFigure(xf.pt(20.0, 11.0), D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddLine(xf.pt(20.0, 7.0));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: xf.pt(18.0, 5.0),
                        size: D2D_SIZE_F { width: xf.size(2.0), height: xf.size(2.0) },
                        rotationAngle: 0.0,
                        sweepDirection: windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.AddLine(xf.pt(6.0, 5.0));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: xf.pt(4.0, 7.0),
                        size: D2D_SIZE_F { width: xf.size(2.0), height: xf.size(2.0) },
                        rotationAngle: 0.0,
                        sweepDirection: windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.AddLine(xf.pt(4.0, 17.0));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: xf.pt(6.0, 19.0),
                        size: D2D_SIZE_F { width: xf.size(2.0), height: xf.size(2.0) },
                        rotationAngle: 0.0,
                        sweepDirection: windows::Win32::Graphics::Direct2D::D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.AddLine(xf.pt(10.0, 19.0));
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    rt.DrawGeometry(&geo, brush, xf.size(w), stroke);
                }
            }
            draw_poly(
                factory,
                rt,
                brush,
                stroke,
                &xf,
                &[(14.0, 14.0), (20.0, 14.0), (20.0, 19.0), (14.0, 19.0)],
                true,
                true,
                w,
            );
        }
        IconId::Window => {
            // Exact design/icons/window.svg: M6 5h12a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z
            let Ok(geo) = (unsafe { factory.CreatePathGeometry() }) else {
                return;
            };
            if let Ok(sink) = unsafe { geo.Open() } {
                unsafe {
                    sink.BeginFigure(xf.pt(6.0, 5.0), D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddLine(xf.pt(18.0, 5.0));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: xf.pt(20.0, 7.0),
                        size: D2D_SIZE_F {
                            width: xf.size(2.0),
                            height: xf.size(2.0),
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.AddLine(xf.pt(20.0, 17.0));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: xf.pt(18.0, 19.0),
                        size: D2D_SIZE_F {
                            width: xf.size(2.0),
                            height: xf.size(2.0),
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.AddLine(xf.pt(6.0, 19.0));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: xf.pt(4.0, 17.0),
                        size: D2D_SIZE_F {
                            width: xf.size(2.0),
                            height: xf.size(2.0),
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.AddLine(xf.pt(4.0, 7.0));
                    sink.AddArc(&D2D1_ARC_SEGMENT {
                        point: xf.pt(6.0, 5.0),
                        size: D2D_SIZE_F {
                            width: xf.size(2.0),
                            height: xf.size(2.0),
                        },
                        rotationAngle: 0.0,
                        sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                        arcSize: D2D1_ARC_SIZE_SMALL,
                    });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    rt.DrawGeometry(&geo, brush, xf.size(w), stroke);
                }
            }
            draw_line(rt, brush, stroke, &xf, 15.0, 9.0, 10.0, 14.0, w);
            draw_poly(
                factory,
                rt,
                brush,
                stroke,
                &xf,
                &[(10.0, 10.5), (10.0, 14.0), (13.5, 14.0)],
                false,
                false,
                w,
            );
        }
    }
}
