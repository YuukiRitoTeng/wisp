//! The visual application home. Its geometry is shared by drawing and input.

use super::*;

const INSET: f32 = 16.0;
const GRID_TOP: f32 = 112.0;
const TILE_H: f32 = 92.0;
const FOOTER_H: f32 = 46.0;
pub const HEIGHT: f32 = 560.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Pinned,
    All,
    Quick,
    Settings,
    App(usize),
}

pub struct Grid {
    width: f32,
    height: f32,
    pub columns: usize,
    pub rows: usize,
    cell: f32,
}

impl Grid {
    pub fn new(width: f32, height: f32) -> Self {
        let space = (width - 2.0 * INSET).max(1.0);
        let columns = (space / 100.0).floor().clamp(1.0, 7.0) as usize;
        let rows = ((height - GRID_TOP - FOOTER_H) / TILE_H).floor().max(1.0) as usize;
        Self {
            width,
            height,
            columns,
            rows,
            cell: space / columns as f32,
        }
    }

    pub fn capacity(&self) -> usize {
        self.columns * self.rows
    }

    fn tile(&self, index: usize) -> D2D_RECT_F {
        let x = INSET + (index % self.columns) as f32 * self.cell;
        let y = GRID_TOP + (index / self.columns) as f32 * TILE_H;
        rect(x + 3.0, y + 3.0, x + self.cell - 3.0, y + TILE_H - 3.0)
    }

    fn button(&self, hit: Hit) -> D2D_RECT_F {
        match hit {
            Hit::Pinned => rect(INSET, 68.0, INSET + 114.0, 102.0),
            Hit::All => rect(INSET + 122.0, 68.0, INSET + 236.0, 102.0),
            Hit::Quick => rect(INSET, self.height - 38.0, INSET + 112.0, self.height - 8.0),
            Hit::Settings => rect(
                self.width - 88.0,
                self.height - 38.0,
                self.width - INSET,
                self.height - 8.0,
            ),
            Hit::App(index) => self.tile(index),
        }
    }

    pub fn hit(&self, x: f32, y: f32, scroll: usize, len: usize) -> Option<Hit> {
        let contains = |r: D2D_RECT_F| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
        for hit in [Hit::Pinned, Hit::All, Hit::Quick, Hit::Settings] {
            if contains(self.button(hit)) {
                return Some(hit);
            }
        }
        for i in 0..self.capacity().min(len.saturating_sub(scroll)) {
            if contains(self.tile(i)) {
                return Some(Hit::App(scroll + i));
            }
        }
        None
    }

    pub fn fit_scroll(&self, selected: usize, scroll: usize) -> usize {
        let row = selected / self.columns;
        let first = (scroll / self.columns).min(row);
        first.max((row + 1).saturating_sub(self.rows)) * self.columns
    }
}

pub(super) unsafe fn draw(t: &mut Target, fm: &Formats, f: &Frame, height: f32, all: bool) {
    unsafe {
        let rt: &ID2D1RenderTarget = &t.rt;
        let p = f.palette;
        let brush = &t.brush;
        let grid = Grid::new(f.width, height);
        brush.SetColor(&p.divider);
        rt.FillRectangle(
            &rect(INSET, layout::INPUT_H, f.width - INSET, layout::INPUT_H + 1.0),
            brush,
        );

        for (hit, label, selected) in [
            (Hit::Pinned, "固定应用", !all),
            (Hit::All, "全部应用", all),
            (Hit::Quick, "快捷操作", false),
            (Hit::Settings, "设置", false),
        ] {
            let bounds = grid.button(hit);
            brush.SetColor(if selected { &p.row_selected } else { &p.tile });
            rt.FillRoundedRectangle(&rounded(bounds, 11.0), brush);
            if selected {
                brush.SetColor(&p.accent);
                let mid = (bounds.left + bounds.right) / 2.0;
                rt.FillRoundedRectangle(
                    &rounded(
                        rect(mid - 12.0, bounds.bottom - 3.0, mid + 12.0, bounds.bottom - 1.0),
                        1.0,
                    ),
                    brush,
                );
            }
            brush.SetColor(&p.text);
            draw_text(rt, label, &fm.small, bounds, brush);
        }

        if f.results.is_empty() {
            brush.SetColor(&p.subtext);
            draw_text(
                rt,
                if all {
                    "正在读取已安装应用…"
                } else {
                    "在全部应用或搜索结果中右键固定应用"
                },
                &fm.small,
                rect(INSET, GRID_TOP, f.width - INSET, height - FOOTER_H),
                brush,
            );
        }
        for (slot, (index, item)) in f
            .results
            .iter()
            .enumerate()
            .skip(f.scroll)
            .take(grid.capacity())
            .enumerate()
        {
            let bounds = grid.tile(slot);
            if index == f.selected {
                brush.SetColor(&p.row_selected);
                rt.FillRoundedRectangle(&rounded(bounds, 12.0), brush);
            }
            let mid = (bounds.left + bounds.right) / 2.0;
            let icon_rect = rect(mid - 18.0, bounds.top + 9.0, mid + 18.0, bounds.top + 45.0);
            let icon = item
                .icon
                .as_ref()
                .and_then(|key| f.icons.get(key).and_then(|px| bitmap(&mut t.bitmaps, rt, key, px)));
            if let Some(icon) = icon {
                rt.DrawBitmap(
                    &icon,
                    Some(&icon_rect),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            } else {
                brush.SetColor(&p.tile);
                rt.FillRoundedRectangle(&rounded(icon_rect, 9.0), brush);
                brush.SetColor(&p.subtext);
                let letter = item
                    .title
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().to_string())
                    .unwrap_or_default();
                draw_text(rt, &letter, &fm.letter, icon_rect, brush);
            }
            brush.SetColor(&p.text);
            draw_text(
                rt,
                &item.title,
                &fm.small,
                rect(
                    bounds.left + 4.0,
                    bounds.top + 49.0,
                    bounds.right - 4.0,
                    bounds.bottom - 4.0,
                ),
                brush,
            );
        }

        if f.results.len() > grid.capacity() {
            let top = GRID_TOP;
            let track = grid.rows as f32 * TILE_H;
            let thumb = (track * grid.capacity() as f32 / f.results.len() as f32).max(12.0);
            let max_scroll = f.results.len().div_ceil(grid.columns).saturating_sub(grid.rows) * grid.columns;
            let y = top + (track - thumb) * f.scroll as f32 / max_scroll.max(1) as f32;
            brush.SetColor(&p.subtext);
            rt.FillRoundedRectangle(&rounded(rect(f.width - 7.0, y, f.width - 4.0, y + thumb), 1.5), brush);
        }
        brush.SetColor(&p.divider);
        rt.FillRectangle(
            &rect(INSET, height - FOOTER_H, f.width - INSET, height - FOOTER_H + 1.0),
            brush,
        );
        if f.width > 440.0 {
            brush.SetColor(&p.subtext);
            let count = format!("{} 个应用 · 右键管理固定项", f.results.len());
            draw_text(
                rt,
                &count,
                &fm.small,
                rect(INSET + 120.0, height - 38.0, f.width - 98.0, height - 8.0),
                brush,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_hit_testing_and_scroll_share_the_same_geometry() {
        let grid = Grid::new(680.0, HEIGHT);
        assert_eq!((grid.columns, grid.rows), (6, 4));
        assert!(grid.hit(25.0, 80.0, 0, 0) == Some(Hit::Pinned));
        assert!(grid.hit(150.0, 80.0, 0, 0) == Some(Hit::All));
        assert!(grid.hit(30.0, 130.0, 12, 13) == Some(Hit::App(12)));
        assert!(grid.hit(160.0, 130.0, 12, 13).is_none());
        assert_eq!(grid.fit_scroll(25, 0), 6);
        assert_eq!(grid.fit_scroll(2, 18), 0);
        assert_eq!(grid.fit_scroll(10, 7), 6);
    }

    #[test]
    fn grid_reflows_on_smaller_monitors() {
        let grid = Grid::new(360.0, 340.0);
        assert_eq!((grid.columns, grid.rows), (3, 1));
        assert_eq!(grid.capacity(), 3);
        assert_eq!(grid.fit_scroll(8, 0), 6);
    }
}
