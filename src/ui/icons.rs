use crate::ui::theme::{COLOR_ACCENT, COLOR_TEXT_MUTED};
use eframe::egui::{self, Vec2};

const REPO_URL: &str = "https://github.com/jocray/setupercent";
const GITHUB_MARK_PATH: &str = "M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12";

pub(crate) fn github_icon(ui: &mut egui::Ui, texture: &egui::TextureHandle, size: f32) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let response = response
        .on_hover_text("GitHub")
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    let color = if response.hovered() {
        COLOR_ACCENT
    } else {
        COLOR_TEXT_MUTED
    };
    ui.painter().image(
        texture.id(),
        rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        color,
    );
    if response.clicked() {
        let _ = open::that(REPO_URL);
    }
}

fn github_mark_points() -> Vec<egui::Pos2> {
    fn next_number(it: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Option<f32> {
        while matches!(it.peek(), Some(' ' | ',')) {
            it.next();
        }
        let mut s = String::new();
        if matches!(it.peek(), Some('-' | '+')) {
            s.push(*it.peek()?);
            it.next();
        }
        let mut digits = 0usize;
        while let Some(&c) = it.peek() {
            if c.is_ascii_digit() {
                s.push(c);
                it.next();
                digits += 1;
            } else {
                break;
            }
        }
        if matches!(it.peek(), Some('.')) {
            s.push('.');
            it.next();
            while let Some(&c) = it.peek() {
                if c.is_ascii_digit() {
                    s.push(c);
                    it.next();
                    digits += 1;
                } else {
                    break;
                }
            }
        }
        if digits == 0 {
            return None;
        }
        s.parse().ok()
    }

    let mut it = GITHUB_MARK_PATH.chars().peekable();
    let mut points = Vec::new();
    let mut cur = egui::pos2(0.0, 0.0);
    let mut cmd = 'M';
    loop {
        while matches!(it.peek(), Some(' ' | ',')) {
            it.next();
        }
        match it.peek() {
            None => break,
            Some(&c) if c.is_ascii_alphabetic() => {
                cmd = c;
                it.next();
            }
            _ => {}
        }
        match cmd {
            'M' => {
                let (Some(x), Some(y)) = (next_number(&mut it), next_number(&mut it)) else {
                    break;
                };
                cur = egui::pos2(x, y);
                points.push(cur);
                cmd = 'L';
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x3), Some(y3)) = (
                    next_number(&mut it),
                    next_number(&mut it),
                    next_number(&mut it),
                    next_number(&mut it),
                    next_number(&mut it),
                    next_number(&mut it),
                ) else {
                    break;
                };
                let (p1, p2, p3) = if cmd == 'c' {
                    (
                        cur + egui::vec2(x1, y1),
                        cur + egui::vec2(x2, y2),
                        cur + egui::vec2(x3, y3),
                    )
                } else {
                    (
                        egui::pos2(x1, y1),
                        egui::pos2(x2, y2),
                        egui::pos2(x3, y3),
                    )
                };
                let p0 = cur;
                const STEPS: u32 = 16;
                for i in 1..=STEPS {
                    let t = i as f32 / STEPS as f32;
                    let mt = 1.0 - t;
                    points.push(egui::pos2(
                        mt * mt * mt * p0.x
                            + 3.0 * mt * mt * t * p1.x
                            + 3.0 * mt * t * t * p2.x
                            + t * t * t * p3.x,
                        mt * mt * mt * p0.y
                            + 3.0 * mt * mt * t * p1.y
                            + 3.0 * mt * t * t * p2.y
                            + t * t * t * p3.y,
                    ));
                }
                cur = p3;
            }
            _ => break,
        }
    }
    points
}

pub(crate) fn github_mark_image(size: usize) -> egui::ColorImage {
    const SS: usize = 4;
    let pts = github_mark_points();
    let n = size * SS;
    let scale = n as f32 / 24.0;
    let poly: Vec<egui::Pos2> = pts
        .iter()
        .map(|p| egui::pos2(p.x * scale, p.y * scale))
        .collect();
    let mut coverage = vec![0u8; n * n];
    if poly.len() >= 3 {
        for row in 0..n {
            let y = row as f32 + 0.5;
            let mut xs: Vec<f32> = Vec::new();
            let mut prev = poly[poly.len() - 1];
            for &cur in &poly {
                if (cur.y > y) != (prev.y > y) {
                    xs.push(prev.x + (y - prev.y) * (cur.x - prev.x) / (cur.y - prev.y));
                }
                prev = cur;
            }
            xs.sort_by(f32::total_cmp);
            for pair in xs.as_chunks::<2>().0 {
                let start = (pair[0] - 0.5).ceil().max(0.0) as usize;
                let end = ((pair[1] - 0.5).ceil().max(0.0) as usize).min(n);
                for col in start..end {
                    coverage[row * n + col] = 1;
                }
            }
        }
    }
    let mut rgba = vec![255u8; size * size * 4];
    for py in 0..size {
        for px in 0..size {
            let mut sum = 0u32;
            for dy in 0..SS {
                for dx in 0..SS {
                    sum += u32::from(coverage[(py * SS + dy) * n + px * SS + dx]);
                }
            }
            rgba[(py * size + px) * 4 + 3] = (sum * 255 / (SS * SS) as u32) as u8;
        }
    }
    egui::ColorImage::from_rgba_unmultiplied([size, size], &rgba)
}