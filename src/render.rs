//! Drawing of the 3D view and the cross-section view.

use eframe::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, Vec2};

use crate::app::{App, Projection};
use crate::geom::*;
use crate::scene::{self, Geom, Scene};

fn c32(c: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

fn stroke_of(c: Color, w: f32) -> Stroke {
    Stroke::new(w, c32(c))
}

/// Draws a ball clipped by its value range (e.g. half a sphere).
fn draw_clipped_ball(
    cam: &crate::app::Camera,
    prims: &mut Vec<(f64, Prim)>,
    b: &crate::scene::BallData,
    cx: f64,
    cy: f64,
) {
    use std::f64::consts::{PI, TAU};
    let nth = 48usize;
    let nph = 24usize;
    let mut pts2: Vec<Pos2> = Vec::with_capacity((nth + 1) * (nph + 1));
    let mut ok: Vec<bool> = Vec::with_capacity((nth + 1) * (nph + 1));
    let mut depth_sum = 0.0f64;
    for i in 0..=nth {
        let th = TAU * i as f64 / nth as f64;
        for j in 0..=nph {
            let ph = -PI / 2.0 + PI * j as f64 / nph as f64;
            let p = b.c.add(V3::new(
                b.r * ph.cos() * th.cos(),
                b.r * ph.cos() * th.sin(),
                b.r * ph.sin(),
            ));
            let (x, y, d) = cam.project(p, cx, cy);
            pts2.push(Pos2::new(x as f32, y as f32));
            ok.push(b.range.contains(p));
            depth_sum += d;
        }
    }
    let depth = depth_sum / pts2.len() as f64;
    let fill = Color32::from_rgba_unmultiplied(b.color.r, b.color.g, b.color.b, b.color.a.min(60));
    let idx = |i: usize, j: usize| i * (nph + 1) + j;
    let mut tris: Vec<[usize; 3]> = Vec::new();
    for i in 0..nth {
        for j in 0..nph {
            let a = idx(i, j);
            let bb = idx(i + 1, j);
            let c = idx(i + 1, j + 1);
            let d = idx(i, j + 1);
            if ok[a] && ok[bb] && ok[c] && ok[d] {
                tris.push([a, bb, c]);
                tris.push([a, c, d]);
            }
        }
    }
    if !tris.is_empty() {
        prims.push((
            depth,
            Prim::Triangles {
                pts: pts2,
                tris,
                color: fill,
            },
        ));
    }
    let project = |pl: &[V3]| -> Vec<Pos2> {
        pl.iter()
            .map(|p| {
                let (x, y, _) = cam.project(*p, cx, cy);
                Pos2::new(x as f32, y as f32)
            })
            .collect()
    };
    let axis_vec = |axis: usize| match axis {
        0 => V3::new(1.0, 0.0, 0.0),
        1 => V3::new(0.0, 1.0, 0.0),
        _ => V3::new(0.0, 0.0, 1.0),
    };
    // Cut circles on the boundaries of the value range
    for axis in 0..3 {
        let Some((lo, hi)) = b.range.axis(axis) else {
            continue;
        };
        for bound in [lo, hi] {
            if !bound.is_finite() {
                continue;
            }
            let delta = bound - b.c.index(axis);
            if delta.abs() > b.r - 1e-9 {
                continue;
            }
            let rr = (b.r * b.r - delta * delta).sqrt();
            let normal = axis_vec(axis);
            let center = b.c.add(normal.mul(delta));
            for pl in circle_arcs_in_range(center, normal, rr, &b.range, 96) {
                prims.push((
                    depth + 1e-6,
                    Prim::Line {
                        pts: project(&pl),
                        stroke: stroke_of(b.color, 1.4),
                    },
                ));
            }
        }
    }
    // Three great circles for a bit of structure
    for axis in 0..3 {
        for pl in circle_arcs_in_range(b.c, axis_vec(axis), b.r, &b.range, 96) {
            prims.push((
                depth + 1e-6,
                Prim::Line {
                    pts: project(&pl),
                    stroke: stroke_of(b.color, 0.8),
                },
            ));
        }
    }
}

fn circle_arcs_in_range(
    center: V3,
    normal: V3,
    radius: f64,
    range: &crate::geom::Range,
    n: usize,
) -> Vec<Vec<V3>> {
    let (u, v) = basis(normal);
    let mut out: Vec<Vec<V3>> = Vec::new();
    let mut cur: Vec<V3> = Vec::new();
    for i in 0..=n {
        let t = std::f64::consts::TAU * i as f64 / n as f64;
        let p = center
            .add(u.mul(radius * t.cos()))
            .add(v.mul(radius * t.sin()));
        if range.contains(p) {
            cur.push(p);
        } else if cur.len() > 1 {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.clear();
        }
    }
    if cur.len() > 1 {
        if out.is_empty() && cur.len() == n + 1 {
            cur.push(cur[0]);
        }
        out.push(cur);
    }
    out
}

/// Draws a cylinder (apex=false) or a cone (apex=true).
fn draw_revolved(
    prims: &mut Vec<(f64, Prim)>,
    cam: &crate::app::Camera,
    cx: f64,
    cy: f64,
    base: V3,
    top: V3,
    r: f64,
    color: Color,
    apex: bool,
) {
    let axis = top.sub(base);
    let len = axis.len();
    if len < 1e-9 || r <= 0.0 {
        return;
    }
    let d = axis.mul(1.0 / len);
    let (u, v) = basis(d);
    let n = 48usize;
    let ring = |center: V3| -> Vec<V3> {
        (0..=n)
            .map(|i| {
                let t = std::f64::consts::TAU * i as f64 / n as f64;
                center.add(u.mul(r * t.cos())).add(v.mul(r * t.sin()))
            })
            .collect()
    };
    let base_ring = ring(base);
    let top_ring = if apex { Vec::new() } else { ring(top) };
    let mut pts: Vec<Pos2> = Vec::new();
    let mut depth = 0.0f64;
    let mut project = |p: V3, pts: &mut Vec<Pos2>, depth: &mut f64| {
        let (x, y, dd) = cam.project(p, cx, cy);
        pts.push(Pos2::new(x as f32, y as f32));
        *depth += dd;
    };
    for p in &base_ring {
        project(*p, &mut pts, &mut depth);
    }
    for p in &top_ring {
        project(*p, &mut pts, &mut depth);
    }
    if apex {
        project(top, &mut pts, &mut depth);
    }
    let depth = depth / pts.len() as f64;
    let mut tris: Vec<[usize; 3]> = Vec::new();
    if apex {
        let ai = pts.len() - 1;
        for i in 0..n {
            tris.push([i, i + 1, ai]);
        }
    } else {
        let off = n + 1;
        for i in 0..n {
            tris.push([i, i + 1, off + i + 1]);
            tris.push([i, off + i + 1, off + i]);
        }
    }
    let fill = Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a.min(120));
    prims.push((
        depth,
        Prim::Triangles {
            pts: pts.clone(),
            tris,
            color: fill,
        },
    ));
    // Rims
    let mut rim_base: Vec<Pos2> = pts[..=n].to_vec();
    rim_base.push(rim_base[0]);
    prims.push((
        depth + 1e-6,
        Prim::Line {
            pts: rim_base,
            stroke: stroke_of(color, 1.6),
        },
    ));
    if !apex {
        let mut rim_top: Vec<Pos2> = pts[n + 1..=2 * n + 1].to_vec();
        rim_top.push(rim_top[0]);
        prims.push((
            depth + 1e-6,
            Prim::Line {
                pts: rim_top,
                stroke: stroke_of(color, 1.6),
            },
        ));
    }
    // A few generatrices
    for k in 0..8 {
        let t = std::f64::consts::TAU * k as f64 / 8.0;
        let pb = base.add(u.mul(r * t.cos())).add(v.mul(r * t.sin()));
        let pt = if apex { top } else { pb.add(axis) };
        let (x1, y1, d1) = cam.project(pb, cx, cy);
        let (x2, y2, d2) = cam.project(pt, cx, cy);
        prims.push((
            (d1 + d2) / 2.0 + 1e-6,
            Prim::Line {
                pts: vec![Pos2::new(x1 as f32, y1 as f32), Pos2::new(x2 as f32, y2 as f32)],
                stroke: stroke_of(color, 0.8),
            },
        ));
    }
}

/// Draws the 3D view in the left 2/3
pub fn draw_3d(app: &mut App, ui: &mut egui::Ui) {
    let size = ui.available_size();
    let (response, painter) = ui.allocate_painter(size, Sense::click_and_drag());
    let rect = response.rect;
    if rect.width() < 10.0 || rect.height() < 10.0 {
        return;
    }
    if rect.width() > 200.0 && rect.height() > 200.0 {
        let changed = (rect.width() - app.camera.fit_w).abs() > rect.width() * 0.25
            || (rect.height() - app.camera.fit_h).abs() > rect.height() * 0.25;
        if !app.camera.fitted || changed {
            app.camera
                .fit(&app.scene.bounds, rect.width() as f64, rect.height() as f64);
            app.camera.fitted = true;
            app.camera.fit_w = rect.width();
            app.camera.fit_h = rect.height();
        }
    }

    // Interaction
    let multi_touch = ui
        .ctx()
        .input(|i| i.multi_touch().map(|m| m.num_touches >= 2).unwrap_or(false));
    if response.dragged_by(egui::PointerButton::Primary) && !multi_touch {
        let d = response.drag_delta();
        app.camera.rotate(d.x as f64, d.y as f64);
    }
    if response.dragged_by(egui::PointerButton::Secondary) {
        let d = response.drag_delta();
        app.camera.pan(d.x as f64, d.y as f64);
    }
    // Touch screens (Android and Seewo all-in-one panels):
    // two fingers moving = pan (same as right drag), pinch = zoom (same as wheel).
    let multi = ui.ctx().input(|i| i.multi_touch());
    match multi {
        Some(m) if m.num_touches >= 2 => {
            app.camera
                .pan(m.translation_delta.x as f64, m.translation_delta.y as f64);
            let z = m.zoom_delta as f64;
            if (z - 1.0).abs() > 1e-4 {
                app.camera.zoom = (app.camera.zoom * z).clamp(0.01, 1e6);
            }
        }
        _ => {
            let zoom_delta = ui.ctx().input(|i| i.zoom_delta());
            if (zoom_delta - 1.0).abs() > 1e-4 {
                app.camera.zoom =
                    (app.camera.zoom * zoom_delta as f64).clamp(0.01, 1e6);
            }
        }
    }
    if response.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll.abs() > 0.0 {
            app.camera.zoom *= (scroll as f64 * 0.0015).exp();
            app.camera.zoom = app.camera.zoom.clamp(0.01, 1e6);
        }
    }

    let bg = ui.visuals().extreme_bg_color;
    painter.rect_filled(rect, 0.0, bg);

    let cx = rect.center().x as f64;
    let cy = rect.center().y as f64;

    // Floor grid on the xOy plane, behind every shape.
    draw_floor_grid(app, &painter, rect, cx, cy, ui.visuals().text_color());

    // Collect primitives
    let mut prims: Vec<(f64, Prim)> = Vec::new();
    for item in &app.scene.items {
        match &item.geom {
            Geom::Point { p, color } => {
                let (x, y, d) = app.camera.project(*p, cx, cy);
                prims.push((
                    d,
                    Prim::Dot {
                        pos: Pos2::new(x as f32, y as f32),
                        r: 4.0,
                        fill: c32(*color),
                        stroke: Stroke::new(1.0, Color32::from_black_alpha(120)),
                    },
                ));
                if let Some(label) = &item.label {
                    prims.push((
                        d - 1e-6,
                        Prim::Text {
                            pos: Pos2::new(x as f32 + 6.0, y as f32 - 6.0),
                            text: label.clone(),
                            color: ui.visuals().text_color(),
                            font: FontId::proportional(14.0),
                        },
                    ));
                }
            }
            Geom::Line(l) => {
                draw_line_prim(&app.camera, &mut prims, l, &app.scene.bounds, cx, cy);
            }
            _ => {}
        }
    }

    // Planes are handled separately (they need the polygon's 3D points)
    for item in &app.scene.items {
        if let Geom::Plane { pl, color } = &item.geom {
            let poly = plane_box_polygon(pl, &app.scene.bounds.expand(0.3));
            if poly.len() < 3 {
                continue;
            }
            let pts: Vec<(f64, Pos2)> = poly
                .iter()
                .map(|p| {
                    let (x, y, d) = app.camera.project(*p, cx, cy);
                    (d, Pos2::new(x as f32, y as f32))
                })
                .collect();
            let depth = pts.iter().map(|(d, _)| *d).sum::<f64>() / pts.len() as f64;
            let fill = Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a.min(45));
            prims.push((
                depth,
                Prim::Poly {
                    pts: pts.into_iter().map(|(_, p)| p).collect(),
                    fill,
                    stroke: stroke_of(*color, 1.5),
                },
            ));
        }
    }

    // Spheres
    for item in &app.scene.items {
        if let Geom::Ball(b) = &item.geom {
            if !b.range.is_empty() {
                draw_clipped_ball(&app.camera, &mut prims, b, cx, cy);
                continue;
            }
            let (x, y, d) = app.camera.project(b.c, cx, cy);
            let r = (b.r * app.camera.zoom) as f32;
            let outline = Color32::from_rgba_unmultiplied(
                b.color.r,
                b.color.g,
                b.color.b,
                b.color.a.max(200),
            );
            prims.push((
                d,
                Prim::Dot {
                    pos: Pos2::new(x as f32, y as f32),
                    r,
                    fill: Color32::from_rgba_unmultiplied(b.color.r, b.color.g, b.color.b, 40),
                    stroke: Stroke::new(1.4, outline),
                },
            ));
            // Two latitude/longitude circles
            for k in 0..2 {
                let mut pts3: Vec<V3> = Vec::new();
                let n = 64;
                for i in 0..=n {
                    let t = i as f64 * std::f64::consts::TAU / n as f64;
                    let (u, v) = if k == 0 {
                        (V3::new(1.0, 0.0, 0.0), V3::new(0.0, 1.0, 0.0))
                    } else {
                        (V3::new(1.0, 0.0, 0.0), V3::new(0.0, 0.0, 1.0))
                    };
                    pts3.push(b.c.add(u.mul(b.r * t.cos())).add(v.mul(b.r * t.sin())));
                }
                let pts: Vec<Pos2> = pts3
                    .iter()
                    .map(|p| {
                        let (x, y, _) = app.camera.project(*p, cx, cy);
                        Pos2::new(x as f32, y as f32)
                    })
                    .collect();
                prims.push((
                    d,
                    Prim::Line {
                        pts,
                        stroke: stroke_of(b.color, 0.8),
                    },
                ));
            }
        }
    }

    // Cylinders and cones
    for item in &app.scene.items {
        match &item.geom {
            Geom::Cylinder(c) => {
                draw_revolved(&mut prims, &app.camera, cx, cy, c.base, c.top, c.r, c.color, false)
            }
            Geom::Cone(c) => {
                draw_revolved(&mut prims, &app.camera, cx, cy, c.base, c.apex, c.r, c.color, true)
            }
            _ => {}
        }
    }

    // Arcs and circles
    for item in &app.scene.items {
        if let Geom::Circle(cd) = &item.geom {
            let n = 96;
            let vdir = cd.n.cross(cd.u).norm();
            let mut pts: Vec<Pos2> = Vec::new();
            let mut depth = 0.0;
            let steps = ((cd.sweep.abs() / std::f64::consts::TAU) * n as f64).ceil() as usize;
            let steps = steps.max(2);
            for i in 0..=steps {
                let t = cd.sweep * i as f64 / steps as f64;
                let w = cd
                    .c
                    .add(cd.u.mul(cd.r * t.cos()))
                    .add(vdir.mul(cd.r * t.sin()));
                let (x, y, d) = app.camera.project(w, cx, cy);
                pts.push(Pos2::new(x as f32, y as f32));
                depth += d;
            }
            depth /= pts.len() as f64;
            prims.push((depth, Prim::Line { pts, stroke: stroke_of(cd.color, 1.6) }));
        }
    }

    // Surfaces
    for item in &app.scene.items {
        if let Geom::Surface { grid, color, .. } = &item.geom {
            let rows = grid.len();
            if rows < 2 {
                continue;
            }
            let cols = grid[0].len();
            // Fill: use a triangle mesh to avoid bad triangulation of convex polygons at grazing angles
            for i in 0..rows - 1 {
                for j in 0..cols - 1 {
                    let cell = [grid[i][j], grid[i][j + 1], grid[i + 1][j + 1], grid[i + 1][j]];
                    if cell.iter().any(|c| c.is_none()) {
                        continue;
                    }
                    let mut pts = [Pos2::ZERO; 4];
                    let mut depth = 0.0;
                    for (k, c) in cell.iter().enumerate() {
                        let p = c.unwrap();
                        let (x, y, d) = app.camera.project(p, cx, cy);
                        pts[k] = Pos2::new(x as f32, y as f32);
                        depth += d;
                    }
                    prims.push((
                        depth / 4.0,
                        Prim::Quad {
                            pts,
                            color: Color32::from_rgba_unmultiplied(
                                color.r,
                                color.g,
                                color.b,
                                color.a.min(90),
                            ),
                        },
                    ));
                }
            }
            // Grid lines: draw only when the whole row / column is complete, so missing points are not connected
            let line_col = Color32::from_rgba_unmultiplied(
                color.r,
                color.g,
                color.b,
                color.a.max(180),
            );
            let proj = |p: V3| {
                let (x, y, _) = app.camera.project(p, cx, cy);
                Pos2::new(x as f32, y as f32)
            };
            for i in (0..rows).step_by(2) {
                let mut pts = Vec::with_capacity(cols);
                let mut ok = true;
                for j in 0..cols {
                    match grid[i][j] {
                        Some(p) => pts.push(proj(p)),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok && pts.len() >= 2 {
                    prims.push((
                        f64::NEG_INFINITY,
                        Prim::Line {
                            pts,
                            stroke: Stroke::new(0.8, line_col),
                        },
                    ));
                }
            }
            for j in (0..cols).step_by(2) {
                let mut pts = Vec::with_capacity(rows);
                let mut ok = true;
                for i in 0..rows {
                    match grid[i][j] {
                        Some(p) => pts.push(proj(p)),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok && pts.len() >= 2 {
                    prims.push((
                        f64::NEG_INFINITY,
                        Prim::Line {
                            pts,
                            stroke: Stroke::new(0.8, line_col),
                        },
                    ));
                }
            }
        }
    }

    // Polygons
    for item in &app.scene.items {
        if let Geom::Polygon { pts, color } = &item.geom {
            if pts.len() < 3 {
                continue;
            }
            let mut projected = Vec::with_capacity(pts.len());
            let mut depth = 0.0;
            for p in pts {
                let (x, y, d) = app.camera.project(*p, cx, cy);
                projected.push(Pos2::new(x as f32, y as f32));
                depth += d;
            }
            depth /= pts.len() as f64;
            let tris = triangulate(&projected);
            if !tris.is_empty() {
                prims.push((
                    depth,
                    Prim::Triangles {
                        pts: projected.clone(),
                        tris,
                        color: Color32::from_rgba_unmultiplied(
                            color.r,
                            color.g,
                            color.b,
                            color.a.min(130),
                        ),
                    },
                ));
            }
            let mut outline = projected;
            outline.push(outline[0]);
            prims.push((
                depth - 1e-6,
                Prim::Line {
                    pts: outline,
                    stroke: stroke_of(*color, 1.5),
                },
            ));
        }
    }

    // Vectors
    for item in &app.scene.items {
        if let Geom::Vector(v, color) = &item.geom {
            let (x1, y1, d1) = app.camera.project(V3::ZERO, cx, cy);
            let (x2, y2, d2) = app.camera.project(*v, cx, cy);
            prims.push((
                (d1 + d2) / 2.0,
                Prim::Arrow {
                    from: Pos2::new(x1 as f32, y1 as f32),
                    to: Pos2::new(x2 as f32, y2 as f32),
                    color: c32(*color),
                },
            ));
        }
    }

    // Sort: far to near
    prims.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    for (_, p) in prims {
        paint_prim(&painter, p);
    }

    // Coordinate axes
    draw_axes(app, &painter, rect, cx, cy);
}

enum Prim {
    Dot {
        pos: Pos2,
        r: f32,
        fill: Color32,
        stroke: Stroke,
    },
    Line {
        pts: Vec<Pos2>,
        stroke: Stroke,
    },
    Poly {
        pts: Vec<Pos2>,
        fill: Color32,
        stroke: Stroke,
    },
    Text {
        pos: Pos2,
        text: String,
        color: Color32,
        font: FontId,
    },
    Arrow {
        from: Pos2,
        to: Pos2,
        color: Color32,
    },
    Quad {
        pts: [Pos2; 4],
        color: Color32,
    },
    Triangles {
        pts: Vec<Pos2>,
        tris: Vec<[usize; 3]>,
        color: Color32,
    },
}

fn paint_prim(painter: &Painter, p: Prim) {
    match p {
        Prim::Dot {
            pos,
            r,
            fill,
            stroke,
        } => {
            if r > 0.5 {
                painter.circle(pos, r, fill, stroke);
            } else {
                painter.circle_filled(pos, 1.5, fill);
            }
        }
        Prim::Line { pts, stroke } => {
            if pts.len() >= 2 {
                painter.add(Shape::line(pts, stroke));
            }
        }
        Prim::Poly { pts, fill, stroke } => {
            if pts.len() >= 3 {
                painter.add(Shape::convex_polygon(pts, fill, stroke));
            }
        }
        Prim::Text {
            pos,
            text,
            color,
            font,
        } => {
            painter.text(pos, Align2::LEFT_BOTTOM, text, font, color);
        }
        Prim::Arrow { from, to, color } => {
            painter.line_segment(
                [from, to],
                Stroke::new(1.6, color),
            );
            let dir = (to - from).normalized();
            let perp = Vec2::new(-dir.y, dir.x);
            let tip = to;
            let a = tip - dir * 10.0 + perp * 4.0;
            let b = tip - dir * 10.0 - perp * 4.0;
            painter.add(Shape::convex_polygon(
                vec![tip, a, b],
                color,
                Stroke::NONE,
            ));
        }
        Prim::Quad { pts, color } => {
            let mut mesh = egui::Mesh::default();
            for p in pts {
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: p,
                    uv: egui::epaint::WHITE_UV,
                    color,
                });
            }
            mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
            painter.add(Shape::mesh(mesh));
        }
        Prim::Triangles { pts, tris, color } => {
            let mut mesh = egui::Mesh::default();
            for p in &pts {
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: *p,
                    uv: egui::epaint::WHITE_UV,
                    color,
                });
            }
            for t in tris {
                mesh.indices
                    .extend_from_slice(&[t[0] as u32, t[1] as u32, t[2] as u32]);
            }
            painter.add(Shape::mesh(mesh));
        }
    }
}

fn point_in_tri(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    let d1 = (p.x - b.x) * (a.y - b.y) - (a.x - b.x) * (p.y - b.y);
    let d2 = (p.x - c.x) * (b.y - c.y) - (b.x - c.x) * (p.y - c.y);
    let d3 = (p.x - a.x) * (c.y - a.y) - (c.x - a.x) * (p.y - a.y);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

/// Ear clipping triangulation of a simple 2D polygon.
fn triangulate(pts: &[Pos2]) -> Vec<[usize; 3]> {
    let n = pts.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    let mut area = 0.0f32;
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        area += a.x * b.y - b.x * a.y;
    }
    let ccw = area > 0.0;
    let mut idx: Vec<usize> = (0..n).collect();
    let mut guard = 0;
    while idx.len() > 3 && guard < 2000 {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for k in 0..m {
            let i0 = idx[(k + m - 1) % m];
            let i1 = idx[k];
            let i2 = idx[(k + 1) % m];
            let a = pts[i0];
            let b = pts[i1];
            let c = pts[i2];
            let cross = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            let convex = if ccw { cross > 1e-9 } else { cross < -1e-9 };
            if !convex {
                continue;
            }
            let mut inside = false;
            for &j in &idx {
                if j == i0 || j == i1 || j == i2 {
                    continue;
                }
                if point_in_tri(pts[j], a, b, c) {
                    inside = true;
                    break;
                }
            }
            if inside {
                continue;
            }
            out.push([i0, i1, i2]);
            idx.remove(k);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

fn draw_line_prim(
    camera: &crate::app::Camera,
    prims: &mut Vec<(f64, Prim)>,
    l: &scene::LineData,
    bounds: &Box3,
    cx: f64,
    cy: f64,
) {
    let mut t0 = l.t.0;
    let mut t1 = l.t.1;
    if !t0.is_finite() {
        t0 = -1e6;
    }
    if !t1.is_finite() {
        t1 = 1e6;
    }
    let big = 1e4;
    let a = l.p.add(l.dir.mul(t0.max(-big)));
    let b = l.p.add(l.dir.mul(t1.min(big)));
    let clipped = clip_segment(a, b, &bounds.expand(0.3));
    let Some((a, b)) = clipped else {
        return;
    };
    let (x1, y1, d1) = camera.project(a, cx, cy);
    let (x2, y2, d2) = camera.project(b, cx, cy);
    prims.push((
        (d1 + d2) / 2.0,
        Prim::Line {
            pts: vec![Pos2::new(x1 as f32, y1 as f32), Pos2::new(x2 as f32, y2 as f32)],
            stroke: stroke_of(l.color, 1.6),
        },
    ));
}

#[allow(dead_code)]
fn draw_grid(app: &App, painter: &Painter, rect: Rect, cx: f64, cy: f64) {
    if app.camera.projection == Projection::Oblique {
        return;
    }
    let b = &app.scene.bounds;
    let span = b.max.x - b.min.x;
    if !span.is_finite() || span <= 0.0 {
        return;
    }
    let step = nice_step(span / 8.0);
    let n = ((span / step).ceil() as i32).clamp(1, 60);
    let z = b.min.z;
    let g = Color32::from_gray(160);
    let g = Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), 55);
    let _ = rect;
    for i in 0..=n {
        let x = b.min.x + i as f64 * step;
        let (x1, y1, _) = app.camera.project(V3::new(x, b.min.y, z), cx, cy);
        let (x2, y2, _) = app.camera.project(V3::new(x, b.max.y, z), cx, cy);
        painter.line_segment(
            [Pos2::new(x1 as f32, y1 as f32), Pos2::new(x2 as f32, y2 as f32)],
            Stroke::new(0.5, g),
        );
    }
    for i in 0..=n {
        let y = b.min.y + i as f64 * step;
        let (x3, y3, _) = app.camera.project(V3::new(b.min.x, y, z), cx, cy);
        let (x4, y4, _) = app.camera.project(V3::new(b.max.x, y, z), cx, cy);
        painter.line_segment(
            [Pos2::new(x3 as f32, y3 as f32), Pos2::new(x4 as f32, y4 as f32)],
            Stroke::new(0.5, g),
        );
    }
}

fn nice_step(raw: f64) -> f64 {
    if raw <= 0.0 {
        return 1.0;
    }
    let exp = raw.log10().floor();
    let base = 10f64.powf(exp);
    let m = raw / base;
    let m = if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    };
    base * m
}

struct AxisScale {
    step: f64,
    len: [f64; 3],
}

impl AxisScale {
    fn count(&self, axis: usize) -> i32 {
        ((self.len[axis] / self.step).floor() as i32).max(2)
    }
}

fn axis_scale(app: &App, rect: Rect) -> AxisScale {
    let zoom = app.camera.zoom.max(1e-6);
    let w = rect.width() as f64;
    let h = rect.height() as f64;
    let visible = w.min(h) / zoom;
    let step = nice_step(visible / 8.0);
    AxisScale {
        step,
        len: [w * 0.45 / zoom, w * 0.45 / zoom, h * 0.45 / zoom],
    }
}

fn tick_text(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{:.2}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Draws the xOy floor grid, like Blender's viewport grid.
fn draw_floor_grid(app: &App, painter: &Painter, rect: Rect, cx: f64, cy: f64, base: Color32) {
    let scale = axis_scale(app, rect);
    let minor = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 75);
    let major = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 150);
    let lx = scale.len[0];
    let ly = scale.len[1];
    let count = ((lx.max(ly) / scale.step).floor() as i32).clamp(2, 40);
    for k in -count..=count {
        let t = k as f64 * scale.step;
        let stroke = if k % 5 == 0 {
            Stroke::new(0.9, major)
        } else {
            Stroke::new(0.6, minor)
        };
        let (x1, y1, _) = app.camera.project(V3::new(t, -ly, 0.0), cx, cy);
        let (x2, y2, _) = app.camera.project(V3::new(t, ly, 0.0), cx, cy);
        painter.line_segment(
            [Pos2::new(x1 as f32, y1 as f32), Pos2::new(x2 as f32, y2 as f32)],
            stroke,
        );
        let (x3, y3, _) = app.camera.project(V3::new(-lx, t, 0.0), cx, cy);
        let (x4, y4, _) = app.camera.project(V3::new(lx, t, 0.0), cx, cy);
        painter.line_segment(
            [Pos2::new(x3 as f32, y3 as f32), Pos2::new(x4 as f32, y4 as f32)],
            stroke,
        );
    }
}

/// Draws the three axes with ticks, numbers, arrow heads and letters.
fn draw_axes(app: &App, painter: &Painter, rect: Rect, cx: f64, cy: f64) {
    let scale = axis_scale(app, rect);
    let axes = [
        (V3::new(1.0, 0.0, 0.0), Color32::from_rgb(220, 80, 80), "x", 0usize),
        (V3::new(0.0, 1.0, 0.0), Color32::from_rgb(70, 175, 80), "y", 1usize),
        (V3::new(0.0, 0.0, 1.0), Color32::from_rgb(90, 120, 235), "z", 2usize),
    ];
    let (ox, oy, _) = app.camera.project(V3::ZERO, cx, cy);
    let origin = Pos2::new(ox as f32, oy as f32);
    for (dir, color, name, index) in axes {
        let len = scale.len[index];
        let count = scale.count(index);
        let (ex, ey, _) = app.camera.project(dir.mul(len), cx, cy);
        let end = Pos2::new(ex as f32, ey as f32);
        let (nx, ny, _) = app.camera.project(dir.mul(-len), cx, cy);
        let neg = Pos2::new(nx as f32, ny as f32);

        let dim = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 80);
        painter.line_segment([neg, origin], Stroke::new(0.9, dim));
        painter.line_segment([origin, end], Stroke::new(1.8, color));

        let d = (end - origin).normalized();
        let perp = Vec2::new(-d.y, d.x);

        painter.add(Shape::convex_polygon(
            vec![
                end + d * 3.0,
                end - d * 11.0 + perp * 4.5,
                end - d * 11.0 - perp * 4.5,
            ],
            color,
            Stroke::NONE,
        ));
        painter.text(
            end + d * 15.0,
            Align2::CENTER_CENTER,
            name,
            FontId::proportional(14.0),
            color,
        );

        for k in 1..=count {
            let v = k as f64 * scale.step;
            let (tx, ty, _) = app.camera.project(dir.mul(v), cx, cy);
            let p = Pos2::new(tx as f32, ty as f32);
            painter.line_segment([p - perp * 4.0, p + perp * 4.0], Stroke::new(1.0, color));
            painter.text(
                p + perp * 11.0,
                Align2::CENTER_CENTER,
                tick_text(v),
                FontId::proportional(10.5),
                color,
            );
        }
    }
}
fn basis(n: V3) -> (V3, V3) {
    let a = if n.x.abs() < 0.9 {
        V3::new(1.0, 0.0, 0.0)
    } else {
        V3::new(0.0, 1.0, 0.0)
    };
    let u = n.cross(a).norm();
    let v = n.cross(u).norm();
    (u, v)
}

// ---------------------------------------------------------------- Cross-section
/// Applies the cross-section display rotation (quarter turns clockwise) and mirrors.
fn cross_transform(x: f64, y: f64, rot: i32, mirror_x: bool, mirror_y: bool) -> (f64, f64) {
    let mut x = x;
    let mut y = y;
    for _ in 0..rot.rem_euclid(4) {
        let nx = y;
        let ny = -x;
        x = nx;
        y = ny;
    }
    if mirror_x {
        x = -x;
    }
    if mirror_y {
        y = -y;
    }
    (x, y)
}

pub fn draw_cross(app: &mut App, ui: &mut egui::Ui) {
    let has_cs = app.doc.cross_section.is_some();
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(app.t("panel.cross_section"))
                .strong()
                .size(15.0),
        );
    });
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(has_cs, egui::Button::new(app.t("panel.mirror_x")))
            .clicked()
        {
            app.cross_mirror_x = !app.cross_mirror_x;
        }
        if ui
            .add_enabled(has_cs, egui::Button::new(app.t("panel.mirror_y")))
            .clicked()
        {
            app.cross_mirror_y = !app.cross_mirror_y;
        }
        if ui
            .add_enabled(has_cs, egui::Button::new(app.t("panel.rotate")))
            .clicked()
        {
            app.cross_rot = (app.cross_rot + 1).rem_euclid(4);
        }
        if ui
            .add_enabled(has_cs, egui::Button::new(app.t("panel.rotate_ccw")))
            .clicked()
        {
            app.cross_rot = (app.cross_rot + 3).rem_euclid(4);
        }
    });
    ui.add_space(2.0);

    let size = ui.available_size();
    let (response, painter) = ui.allocate_painter(size, Sense::hover());
    let rect = response.rect;
    painter.rect_filled(rect, 0.0, ui.visuals().panel_fill);

    let Some(spec) = app.doc.cross_section.clone() else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            app.t("panel.cross_section.empty"),
            FontId::proportional(16.0),
            ui.visuals().weak_text_color(),
        );
        return;
    };

    let env = scene::Env {
        vars: app.scene.vars.clone(),
    };
    let toks = crate::lexer::tokenize(&spec);
    let plane = scene::parse_plane_tokens(
        &toks,
        &env,
        &app.scene.points,
        &app.scene.lines,
        &app.scene.planes,
    );
    let Some(plane) = plane else {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            app.t("panel.cross_section.empty"),
            FontId::proportional(16.0),
            ui.visuals().weak_text_color(),
        );
        return;
    };

    let rot = app.cross_rot;
    let mirror_x = app.cross_mirror_x;
    let mirror_y = app.cross_mirror_y;
    let cs = scene::cross_section(&app.scene, &plane);

    // Raw (unrotated) and display (rotated/mirrored) 2D extents
    let (u, v) = plane.basis();
    let origin = plane.n.mul(plane.d);
    let project = |p: V3| -> (f64, f64, f64, f64) {
        let q = p.sub(origin);
        let (rx, ry) = (q.dot(u), q.dot(v));
        let (tx, ty) = cross_transform(rx, ry, rot, mirror_x, mirror_y);
        (tx, ty, rx, ry)
    };
    let mut minx = f64::INFINITY;
    let mut maxx = f64::NEG_INFINITY;
    let mut miny = f64::INFINITY;
    let mut maxy = f64::NEG_INFINITY;
    let mut rminx = f64::INFINITY;
    let mut rmaxx = f64::NEG_INFINITY;
    let mut rminy = f64::INFINITY;
    let mut rmaxy = f64::NEG_INFINITY;
    let mut add = |x: f64, y: f64, rx: f64, ry: f64| {
        minx = minx.min(x);
        maxx = maxx.max(x);
        miny = miny.min(y);
        maxy = maxy.max(y);
        rminx = rminx.min(rx);
        rmaxx = rmaxx.max(rx);
        rminy = rminy.min(ry);
        rmaxy = rmaxy.max(ry);
    };
    for (a, b) in &cs.segments {
        let (x1, y1, rx1, ry1) = project(*a);
        let (x2, y2, rx2, ry2) = project(*b);
        add(x1, y1, rx1, ry1);
        add(x2, y2, rx2, ry2);
    }
    for (p, _, _) in &cs.points {
        let (x, y, rx, ry) = project(*p);
        add(x, y, rx, ry);
    }
    for (c, r, _) in &cs.circles {
        let (x, y, rx, ry) = project(*c);
        add(x - r, y - r, rx - r, ry - r);
        add(x + r, y + r, rx + r, ry + r);
    }
    for (pts, _) in &cs.polylines {
        for p in pts {
            let (x, y, rx, ry) = project(*p);
            add(x, y, rx, ry);
        }
    }
    if !minx.is_finite() {
        minx = -1.0;
        maxx = 1.0;
        miny = -1.0;
        maxy = 1.0;
    }
    if !rminx.is_finite() {
        rminx = -1.0;
        rmaxx = 1.0;
        rminy = -1.0;
        rmaxy = 1.0;
    }
    let spanx = (maxx - minx).max(1e-6);
    let spany = (maxy - miny).max(1e-6);
    let area = Rect::from_min_max(
        rect.min + Vec2::new(20.0, 14.0),
        rect.max - Vec2::new(20.0, 20.0),
    );
    let scale = (area.width() as f64 / spanx).min(area.height() as f64 / spany) * 0.85;
    let cx = (minx + maxx) / 2.0;
    let cy = (miny + maxy) / 2.0;
    let c2 = area.center();
    let map = |x: f64, y: f64| -> Pos2 {
        Pos2::new(
            c2.x + ((x - cx) * scale) as f32,
            c2.y - ((y - cy) * scale) as f32,
        )
    };

    // Coordinate axes (they turn with the figure)
    let ax = Stroke::new(0.8, Color32::from_gray(150));
    let (xa, ya) = cross_transform(rminx, 0.0, rot, mirror_x, mirror_y);
    let (xb, yb) = cross_transform(rmaxx, 0.0, rot, mirror_x, mirror_y);
    let (xc, yc) = cross_transform(0.0, rminy, rot, mirror_x, mirror_y);
    let (xd, yd) = cross_transform(0.0, rmaxy, rot, mirror_x, mirror_y);
    painter.line_segment([map(xa, ya), map(xb, yb)], ax);
    painter.line_segment([map(xc, yc), map(xd, yd)], ax);

    // Line segments
    for (a, b) in &cs.segments {
        let (x1, y1, _, _) = project(*a);
        let (x2, y2, _, _) = project(*b);
        painter.line_segment(
            [map(x1, y1), map(x2, y2)],
            Stroke::new(1.4, ui.visuals().text_color()),
        );
    }
    // Circles
    for (c, r, color) in &cs.circles {
        let (x, y, _, _) = project(*c);
        let center = map(x, y);
        let rr = (*r * scale) as f32;
        painter.circle_stroke(center, rr, stroke_of(*color, 1.4));
    }
    // Polylines
    for (pts, color) in &cs.polylines {
        let pp: Vec<Pos2> = pts
            .iter()
            .map(|p| {
                let (x, y, _, _) = project(*p);
                map(x, y)
            })
            .collect();
        painter.add(Shape::line(pp, stroke_of(*color, 1.4)));
    }
    // Points and their names
    for (p, color, name) in &cs.points {
        let (x, y, _, _) = project(*p);
        let pos = map(x, y);
        painter.circle_filled(pos, 3.0, c32(*color));
        if let Some(label) = name {
            painter.text(
                pos + Vec2::new(6.0, -6.0),
                Align2::LEFT_BOTTOM,
                label,
                FontId::proportional(13.0),
                ui.visuals().text_color(),
            );
        }
    }
}
