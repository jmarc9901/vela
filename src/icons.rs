use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Rounding, Shape, Stroke};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Files,
    Search,
    Constellation,
    Spark,
    Plug,
    Clock,
    Gear,
    Info,
    Close,
    ChevronRight,
    ChevronDown,
    Plus,
    Folder,
    FolderOpen,
    File,
    Save,
    GitBranch,
    Terminal,
    Refresh,
    Trash,
    Pencil,
    Play,
    Stop,
    Send,
    Copy,
    Check,
    ArrowUpRight,
    Minus,
    Square,
    Bolt,
    Shield,
    Book,
    Palette,
    Wand,
    PanelLeft,
    Layout,
}

fn pt(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.left() + r.width() * x, r.top() + r.height() * y)
}

pub fn paint_icon(painter: &Painter, icon: Icon, r: Rect, color: Color32) {
    let s = (r.width().min(r.height()) * 0.085).clamp(1.0, 2.0);
    let st = Stroke::new(s, color);
    let rr = Rounding::same(1.5);
    match icon {
        Icon::Files => {
            let a = Rect::from_min_max(pt(r, 0.28, 0.16), pt(r, 0.82, 0.66));
            let b = Rect::from_min_max(pt(r, 0.18, 0.32), pt(r, 0.72, 0.84));
            painter.rect_stroke(a, rr, st);
            painter.rect_filled(b, rr, color.gamma_multiply(0.10));
            painter.rect_stroke(b, rr, st);
        }
        Icon::Search => {
            painter.circle_stroke(pt(r, 0.44, 0.44), r.width() * 0.22, st);
            painter.line_segment([pt(r, 0.61, 0.61), pt(r, 0.82, 0.82)], st);
        }
        Icon::Constellation => {
            let a = pt(r, 0.24, 0.68);
            let b = pt(r, 0.50, 0.30);
            let c = pt(r, 0.78, 0.60);
            painter.line_segment([a, b], Stroke::new(s * 0.8, color.gamma_multiply(0.55)));
            painter.line_segment([b, c], Stroke::new(s * 0.8, color.gamma_multiply(0.55)));
            painter.circle_filled(a, r.width() * 0.075, color);
            painter.circle_filled(b, r.width() * 0.085, color);
            painter.circle_filled(c, r.width() * 0.065, color);
        }
        Icon::Spark => {
            let c = r.center();
            let outer = r.width() * 0.36;
            let inner = r.width() * 0.09;
            let mut pts = Vec::new();
            for i in 0..8 {
                let ang = std::f32::consts::FRAC_PI_2 * (i as f32) / 2.0
                    + std::f32::consts::FRAC_PI_4 * 0.0;
                let rad = if i % 2 == 0 { outer } else { inner };
                let a =
                    i as f32 * std::f32::consts::PI / 4.0 - std::f32::consts::FRAC_PI_2 + ang * 0.0;
                pts.push(pos2(c.x + rad * a.cos(), c.y + rad * a.sin()));
            }
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Plug => {
            let c = r.center();
            let rad = r.width() * 0.30;
            let mut pts = Vec::new();
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0 - std::f32::consts::FRAC_PI_2;
                pts.push(pos2(c.x + rad * a.cos(), c.y + rad * a.sin()));
            }
            painter.add(Shape::closed_line(pts, st));
            painter.circle_filled(c, r.width() * 0.075, color);
        }
        Icon::Clock => {
            painter.circle_stroke(r.center(), r.width() * 0.32, st);
            painter.line_segment([r.center(), pt(r, 0.50, 0.27)], st);
            painter.line_segment([r.center(), pt(r, 0.68, 0.56)], st);
        }
        Icon::Gear => {
            let c = r.center();
            painter.circle_stroke(c, r.width() * 0.18, st);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let a1 = pos2(
                    c.x + r.width() * 0.27 * a.cos(),
                    c.y + r.width() * 0.27 * a.sin(),
                );
                let a2 = pos2(
                    c.x + r.width() * 0.37 * a.cos(),
                    c.y + r.width() * 0.37 * a.sin(),
                );
                painter.line_segment([a1, a2], st);
            }
        }
        Icon::Info => {
            painter.circle_stroke(r.center(), r.width() * 0.33, st);
            painter.circle_filled(pt(r, 0.5, 0.33), r.width() * 0.045, color);
            painter.line_segment([pt(r, 0.5, 0.47), pt(r, 0.5, 0.68)], st);
        }
        Icon::Close => {
            painter.line_segment([pt(r, 0.3, 0.3), pt(r, 0.7, 0.7)], st);
            painter.line_segment([pt(r, 0.7, 0.3), pt(r, 0.3, 0.7)], st);
        }
        Icon::ChevronRight => {
            painter.line_segment([pt(r, 0.4, 0.28), pt(r, 0.64, 0.5)], st);
            painter.line_segment([pt(r, 0.64, 0.5), pt(r, 0.4, 0.72)], st);
        }
        Icon::ChevronDown => {
            painter.line_segment([pt(r, 0.28, 0.4), pt(r, 0.5, 0.64)], st);
            painter.line_segment([pt(r, 0.5, 0.64), pt(r, 0.72, 0.4)], st);
        }
        Icon::Plus => {
            painter.line_segment([pt(r, 0.5, 0.26), pt(r, 0.5, 0.74)], st);
            painter.line_segment([pt(r, 0.26, 0.5), pt(r, 0.74, 0.5)], st);
        }
        Icon::Folder | Icon::FolderOpen => {
            let body = Rect::from_min_max(pt(r, 0.16, 0.36), pt(r, 0.84, 0.78));
            painter.rect_stroke(body, rr, st);
            let tab = Rect::from_min_max(pt(r, 0.16, 0.26), pt(r, 0.48, 0.38));
            painter.rect_stroke(tab, rr, st);
            if icon == Icon::FolderOpen {
                painter.line_segment(
                    [pt(r, 0.22, 0.50), pt(r, 0.94, 0.50)],
                    Stroke::new(s * 0.8, color.gamma_multiply(0.5)),
                );
            }
        }
        Icon::File => {
            let body = Rect::from_min_max(pt(r, 0.26, 0.14), pt(r, 0.74, 0.86));
            painter.rect_stroke(body, rr, st);
            painter.line_segment([pt(r, 0.56, 0.14), pt(r, 0.74, 0.32)], st);
            painter.line_segment(
                [pt(r, 0.34, 0.52), pt(r, 0.66, 0.52)],
                Stroke::new(s * 0.8, color.gamma_multiply(0.5)),
            );
            painter.line_segment(
                [pt(r, 0.34, 0.66), pt(r, 0.60, 0.66)],
                Stroke::new(s * 0.8, color.gamma_multiply(0.5)),
            );
        }
        Icon::Save => {
            let body = Rect::from_min_max(pt(r, 0.2, 0.2), pt(r, 0.8, 0.8));
            painter.rect_stroke(body, rr, st);
            painter.rect_filled(
                Rect::from_min_max(pt(r, 0.36, 0.2), pt(r, 0.64, 0.42)),
                rr,
                color.gamma_multiply(0.35),
            );
            painter.rect_stroke(
                Rect::from_min_max(pt(r, 0.34, 0.56), pt(r, 0.66, 0.8)),
                rr,
                st,
            );
        }
        Icon::GitBranch => {
            painter.circle_stroke(pt(r, 0.32, 0.24), r.width() * 0.07, st);
            painter.circle_stroke(pt(r, 0.32, 0.76), r.width() * 0.07, st);
            painter.circle_stroke(pt(r, 0.70, 0.44), r.width() * 0.07, st);
            painter.line_segment([pt(r, 0.32, 0.31), pt(r, 0.32, 0.69)], st);
            painter.line_segment([pt(r, 0.32, 0.44), pt(r, 0.56, 0.44)], st);
            painter.line_segment([pt(r, 0.56, 0.44), pt(r, 0.70, 0.44)], st);
        }
        Icon::Terminal => {
            let body = Rect::from_min_max(pt(r, 0.14, 0.22), pt(r, 0.86, 0.78));
            painter.rect_stroke(body, rr, st);
            painter.line_segment([pt(r, 0.28, 0.40), pt(r, 0.40, 0.50)], st);
            painter.line_segment([pt(r, 0.40, 0.50), pt(r, 0.28, 0.60)], st);
            painter.line_segment([pt(r, 0.48, 0.62), pt(r, 0.66, 0.62)], st);
        }
        Icon::Refresh => {
            arc(painter, r.center(), r.width() * 0.30, -2.6, 2.2, st);
            let tip = pos2(
                r.center().x + r.width() * 0.30 * 2.2f32.cos(),
                r.center().y + r.width() * 0.30 * 2.2f32.sin(),
            );
            painter.line_segment(
                [
                    tip,
                    pos2(tip.x - r.width() * 0.04, tip.y - r.width() * 0.13),
                ],
                st,
            );
            painter.line_segment(
                [
                    tip,
                    pos2(tip.x + r.width() * 0.10, tip.y - r.width() * 0.02),
                ],
                st,
            );
        }
        Icon::Trash => {
            painter.line_segment([pt(r, 0.24, 0.30), pt(r, 0.76, 0.30)], st);
            painter.line_segment([pt(r, 0.40, 0.20), pt(r, 0.60, 0.20)], st);
            painter.rect_stroke(
                Rect::from_min_max(pt(r, 0.30, 0.36), pt(r, 0.70, 0.80)),
                rr,
                st,
            );
            painter.line_segment(
                [pt(r, 0.44, 0.46), pt(r, 0.44, 0.70)],
                Stroke::new(s * 0.8, color.gamma_multiply(0.6)),
            );
            painter.line_segment(
                [pt(r, 0.56, 0.46), pt(r, 0.56, 0.70)],
                Stroke::new(s * 0.8, color.gamma_multiply(0.6)),
            );
        }
        Icon::Pencil => {
            painter.line_segment([pt(r, 0.24, 0.76), pt(r, 0.66, 0.34)], st);
            painter.line_segment([pt(r, 0.66, 0.34), pt(r, 0.76, 0.44)], st);
            painter.line_segment([pt(r, 0.24, 0.76), pt(r, 0.30, 0.62)], st);
            painter.line_segment([pt(r, 0.30, 0.62), pt(r, 0.24, 0.76)], st);
            painter.add(Shape::convex_polygon(
                vec![pt(r, 0.22, 0.80), pt(r, 0.30, 0.64), pt(r, 0.36, 0.70)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![pt(r, 0.34, 0.22), pt(r, 0.78, 0.5), pt(r, 0.34, 0.78)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Stop => {
            painter.rect_filled(
                Rect::from_min_max(pt(r, 0.32, 0.32), pt(r, 0.68, 0.68)),
                rr,
                color,
            );
        }
        Icon::Send => {
            painter.line_segment([pt(r, 0.18, 0.50), pt(r, 0.82, 0.24)], st);
            painter.line_segment([pt(r, 0.82, 0.24), pt(r, 0.58, 0.80)], st);
            painter.line_segment([pt(r, 0.58, 0.80), pt(r, 0.46, 0.58)], st);
            painter.line_segment([pt(r, 0.46, 0.58), pt(r, 0.82, 0.24)], st);
        }
        Icon::Copy => {
            painter.rect_stroke(
                Rect::from_min_max(pt(r, 0.30, 0.30), pt(r, 0.74, 0.80)),
                rr,
                st,
            );
            painter.rect_stroke(
                Rect::from_min_max(pt(r, 0.22, 0.20), pt(r, 0.62, 0.62)),
                rr,
                st,
            );
        }
        Icon::Check => {
            painter.line_segment([pt(r, 0.24, 0.52), pt(r, 0.44, 0.72)], st);
            painter.line_segment([pt(r, 0.44, 0.72), pt(r, 0.78, 0.30)], st);
        }
        Icon::ArrowUpRight => {
            painter.line_segment([pt(r, 0.28, 0.72), pt(r, 0.72, 0.28)], st);
            painter.line_segment([pt(r, 0.44, 0.28), pt(r, 0.72, 0.28)], st);
            painter.line_segment([pt(r, 0.72, 0.28), pt(r, 0.72, 0.56)], st);
        }
        Icon::Minus => {
            painter.line_segment([pt(r, 0.26, 0.5), pt(r, 0.74, 0.5)], st);
        }
        Icon::Square => {
            painter.rect_stroke(
                Rect::from_min_max(pt(r, 0.26, 0.26), pt(r, 0.74, 0.74)),
                rr,
                st,
            );
        }
        Icon::Bolt => {
            painter.add(Shape::convex_polygon(
                vec![
                    pt(r, 0.56, 0.12),
                    pt(r, 0.28, 0.54),
                    pt(r, 0.48, 0.54),
                    pt(r, 0.40, 0.88),
                    pt(r, 0.74, 0.42),
                    pt(r, 0.52, 0.42),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Shield => {
            let mut pts = vec![
                pt(r, 0.5, 0.14),
                pt(r, 0.80, 0.28),
                pt(r, 0.76, 0.58),
                pt(r, 0.5, 0.84),
                pt(r, 0.24, 0.58),
                pt(r, 0.20, 0.28),
            ];
            pts.push(pt(r, 0.5, 0.14));
            painter.add(Shape::closed_line(pts, st));
            painter.line_segment([pt(r, 0.36, 0.48), pt(r, 0.48, 0.60)], st);
            painter.line_segment([pt(r, 0.48, 0.60), pt(r, 0.66, 0.38)], st);
        }
        Icon::Book => {
            let l = Rect::from_min_max(pt(r, 0.16, 0.20), pt(r, 0.50, 0.82));
            let rgt = Rect::from_min_max(pt(r, 0.50, 0.20), pt(r, 0.84, 0.82));
            painter.rect_stroke(l, rr, st);
            painter.rect_stroke(rgt, rr, st);
            painter.line_segment(
                [pt(r, 0.50, 0.24), pt(r, 0.50, 0.80)],
                Stroke::new(s * 0.8, color.gamma_multiply(0.5)),
            );
        }
        Icon::Palette => {
            painter.circle_stroke(pt(r, 0.5, 0.52), r.width() * 0.30, st);
            for (x, y) in [
                (0.5, 0.30),
                (0.68, 0.44),
                (0.64, 0.66),
                (0.40, 0.72),
                (0.32, 0.50),
            ] {
                painter.circle_filled(pt(r, x, y), r.width() * 0.045, color);
            }
        }
        Icon::Wand => {
            painter.line_segment([pt(r, 0.24, 0.76), pt(r, 0.68, 0.32)], st);
            painter.line_segment(
                [pt(r, 0.58, 0.22), pt(r, 0.62, 0.30)],
                Stroke::new(s * 0.8, color),
            );
            painter.line_segment(
                [pt(r, 0.74, 0.38), pt(r, 0.78, 0.46)],
                Stroke::new(s * 0.8, color),
            );
            painter.line_segment(
                [pt(r, 0.68, 0.58), pt(r, 0.76, 0.58)],
                Stroke::new(s * 0.8, color),
            );
        }
        Icon::PanelLeft => {
            painter.rect_stroke(
                Rect::from_min_max(pt(r, 0.16, 0.22), pt(r, 0.84, 0.78)),
                rr,
                st,
            );
            painter.line_segment([pt(r, 0.38, 0.22), pt(r, 0.38, 0.78)], st);
        }
        Icon::Layout => {
            painter.rect_stroke(
                Rect::from_min_max(pt(r, 0.16, 0.20), pt(r, 0.84, 0.80)),
                rr,
                st,
            );
            painter.line_segment([pt(r, 0.16, 0.38), pt(r, 0.84, 0.38)], st);
            painter.line_segment([pt(r, 0.56, 0.38), pt(r, 0.56, 0.80)], st);
        }
    }
}

fn arc(painter: &Painter, c: Pos2, radius: f32, from: f32, to: f32, stroke: Stroke) {
    let steps = 22;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = from + (to - from) * (i as f32 / steps as f32);
        pts.push(pos2(c.x + radius * t.cos(), c.y + radius * t.sin()));
    }
    painter.add(Shape::line(pts, stroke));
}

pub fn icon_rect(center: Pos2, size: f32) -> Rect {
    Rect::from_center_size(center, vec2(size, size))
}
