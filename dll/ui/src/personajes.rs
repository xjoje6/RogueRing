//! Pantalla de Personajes: el personaje de verdad en el mundo, de frente a la cámara, y arriba, por
//! encima de su cabeza, una banda con su nombre y su pasiva, las armas iniciales en fila (con su marco
//! de objeto), sus invocaciones y sus apariencias.

use imgui::{TextureId, Ui};
use rogue_core::idioma::t;

use crate::Fonts;
use crate::adorno;
use crate::estilo::{self, APAGADA, CLARA, FONDO, LINEA, ORO, SANGRE, TENUE, TINTA, c};
use crate::mapa::MapTextures;

pub struct PersonajesView {
    pub nombre: String,
    pub lema: String,
    pub pasiva: String,
    /// (nombre, tipo, candado, icono) de cada arma inicial; el candado dice qué falta para elegirla.
    pub armas: Vec<(String, String, Option<String>, Option<TextureId>)>,
    pub arma_sel: usize,
    pub arma_equipada: usize,
    /// (nombre, candado) de sus apariencias, la de siempre primero, y la elegida.
    pub apariencias: Vec<(String, Option<String>)>,
    pub apariencia_sel: usize,
    pub apariencia_equipada: usize,
    /// (nombre, candado) de sus invocaciones (el Invocador) y la elegida.
    pub invocaciones: Vec<(String, Option<String>)>,
    pub invocacion_sel: usize,
    pub invocacion_equipada: usize,
    /// Personaje que se ve y cuántos hay.
    pub idx: usize,
    pub total: usize,
    /// Segundos desde que se abrió la pantalla y desde el último cambio.
    pub t: f32,
    pub t_sel: f32,
}

/// Draws a small vector padlock icon (avoids relying on non-Latin font glyphs).
fn dibujar_candado(dl: &imgui::DrawListMut, x: f32, y: f32, s: f32, col: imgui::ImColor32) {
    // Shackle arch above the body.
    let bw = 13.0 * s;
    let bh = 10.0 * s;
    let sx0 = x + 3.0 * s;
    let sx1 = x + bw - 3.0 * s;
    let sy0 = y;
    let sy1 = y + 7.5 * s;
    dl.add_rect([sx0, sy0], [sx1, sy1 + 2.0 * s], col).rounding(3.5 * s).thickness((1.8 * s).max(1.0)).build();
    // Lock body.
    let by0 = y + 6.5 * s;
    dl.add_rect([x, by0], [x + bw, by0 + bh], col).rounding(2.0 * s).filled(true).build();
}

pub fn draw(ui: &Ui, v: &PersonajesView, tex: &MapTextures, fonts: &Fonts) {
    let lz = estilo::Lienzo::new(ui);
    let dl = ui.get_background_draw_list();
    let a0 = adorno::appear(v.t, 0);
    // Banda horizontal arriba, por encima de la cabeza del personaje: el resto es el mundo con él de
    // frente, entero a la vista.
    let alto = lz.y(330.0);
    dl.add_rect([0.0, 0.0], [lz.w, alto], c(FONDO, 0.9 * a0)).filled(true).build();
    dl.add_line([0.0, alto], [lz.w, alto], c(LINEA, a0)).thickness(lz.d(1.5)).build();
    let top = lz.y(44.0);

    // Quién es.
    let x = lz.x(90.0);
    let k = adorno::ease_out(v.t_sel / 0.25);
    estilo::texto(ui, &dl, fonts.grande, [x, top - lz.d(6.0)], c(TINTA, k * a0), &v.nombre);
    let nw = estilo::ancho(ui, fonts.grande, &v.nombre);
    estilo::texto(ui, &dl, fonts.nota, [x + nw + lz.d(22.0), top + lz.d(14.0)], c(TENUE, a0), &format!("{} / {}", v.idx + 1, v.total));
    let y = estilo::parrafo(ui, &dl, fonts.nota, [x, top + lz.d(66.0)], lz.d(540.0), lz.d(32.0), c(ORO, a0), &v.lema, 2);
    estilo::parrafo(ui, &dl, fonts.texto, [x, y + lz.d(8.0)], lz.d(540.0), lz.d(38.0), c(TINTA, a0), &v.pasiva, 4);

    // Armas iniciales: los marcos en fila; la elegida, clara, con su nombre debajo.
    let ax = lz.x(700.0);
    estilo::texto(ui, &dl, fonts.nota, [ax, top], c(TENUE, a0), t("Starting weapon"));
    let marco = lz.d(104.0);
    let mw = estilo::ancho_marco(marco);
    let paso = mw + lz.d(30.0);
    for (i, (_, _, candado, icon)) in v.armas.iter().enumerate() {
        let a = adorno::appear(v.t, i + 1);
        let sel = i == v.arma_sel;
        let eq = i == v.arma_equipada;
        let mx = ax + i as f32 * paso;
        let my = top + lz.d(48.0);
        if sel {
            estilo::barra_sel(&dl, &tex.menu, &lz, mx + lz.d(20.0), my + lz.d(10.0), mx + mw + lz.d(10.0), my + marco - lz.d(10.0), a);
        }
        let luz = if candado.is_some() { if sel { 0.6 } else { 0.35 } } else if sel { 1.0 } else { 0.7 };
        estilo::marco_icono(&dl, &tex.menu, *icon, mx, my, marco, luz, a);
        if candado.is_some() {
            dibujar_candado(&dl, mx + mw - lz.d(22.0), my + lz.d(8.0), lz.s * 1.15, c(SANGRE, a));
        }
        if eq {
            dl.add_rect([mx + lz.d(18.0), my + marco + lz.d(4.0)], [mx + mw - lz.d(18.0), my + marco + lz.d(8.0)], c(ORO, a))
                .filled(true)
                .build();
        }
    }
    if let Some((nombre, tipo, candado, _)) = v.armas.get(v.arma_sel) {
        let ny = top + lz.d(48.0) + marco + lz.d(22.0);
        estilo::texto(ui, &dl, fonts.texto, [ax, ny], c(CLARA, a0), nombre);
        let nw = estilo::ancho(ui, fonts.texto, nombre);
        if candado.is_some() {
            estilo::texto(ui, &dl, fonts.caption, [ax + nw + lz.d(14.0), ny + lz.d(7.0)], c(SANGRE, a0), t("Locked"));
        } else if v.arma_sel == v.arma_equipada {
            estilo::texto(ui, &dl, fonts.caption, [ax + nw + lz.d(14.0), ny + lz.d(7.0)], c(ORO, a0), t("Equipped"));
        }
        let (linea, col) = match candado {
            Some(k) if !tipo.is_empty() => (format!("{tipo}  -  {k}"), SANGRE),
            Some(k) => (k.clone(), SANGRE),
            None => (tipo.clone(), APAGADA),
        };
        let linea = estilo::ajustar(ui, fonts.nota, &linea, lz.d(460.0));
        estilo::texto(ui, &dl, fonts.nota, [ax, ny + lz.d(40.0)], c(col, a0), &linea);
    }

    // Invocaciones y apariencias, en columnas: la elegida en claro con su marca; las bloqueadas,
    // apagadas y con lo que falta debajo.
    let lista = |x: f32, titulo: &str, items: &[(String, Option<String>)], sel_idx: usize, eq_idx: usize| {
        estilo::texto(ui, &dl, fonts.nota, [x, top], c(TENUE, a0), titulo);
        let mut y = top + lz.d(46.0);
        for (i, (nombre, candado)) in items.iter().enumerate() {
            let sel = i == sel_idx;
            let eq = i == eq_idx && candado.is_none();
            let locked = candado.is_some();
            let luz = if locked { if sel { 0.8 } else { 0.45 } } else { 1.0 };
            if sel {
                let bar_col = if locked { SANGRE } else { ORO };
                dl.add_rect([x, y + lz.d(8.0)], [x + lz.d(5.0), y + lz.d(30.0)], c(bar_col, a0)).filled(true).build();
            }
            let mut tx = x + lz.d(20.0);
            if locked {
                dibujar_candado(&dl, tx, y + lz.d(11.0), lz.s * 0.9, c(SANGRE, a0 * if sel { 1.0 } else { 0.75 }));
                tx += lz.d(20.0);
            }
            let max_w = if eq && sel_idx != eq_idx { lz.d(220.0) } else { lz.d(330.0) - (tx - (x + lz.d(20.0))) };
            let n = estilo::ajustar(ui, fonts.texto, nombre, max_w);
            estilo::texto(ui, &dl, fonts.texto, [tx, y], c(if sel { CLARA } else { APAGADA }, a0 * luz), &n);
            if eq && sel_idx != eq_idx {
                let nw = estilo::ancho(ui, fonts.texto, &n);
                estilo::texto(ui, &dl, fonts.caption, [tx + nw + lz.d(10.0), y + lz.d(7.0)], c(ORO, a0 * 0.9), t("Equipped"));
            }
            y += lz.d(38.0);
            if let Some(k) = candado {
                let k = estilo::ajustar(ui, fonts.caption, k, lz.d(330.0));
                estilo::texto(ui, &dl, fonts.caption, [x + lz.d(20.0), y - lz.d(2.0)], c(SANGRE, a0 * if sel { 1.0 } else { 0.8 }), &k);
                y += lz.d(26.0);
            }
            y += lz.d(6.0);
        }
    };
    let mut cx = lz.x(1190.0);
    if !v.invocaciones.is_empty() {
        lista(cx, t("Summon"), &v.invocaciones, v.invocacion_sel, v.invocacion_equipada);
        cx += lz.d(370.0);
    }
    if v.apariencias.len() > 1 {
        lista(cx, t("Appearance"), &v.apariencias, v.apariencia_sel, v.apariencia_equipada);
    }

    let mut ayuda = vec![("^v", "Character"), ("<>", "Weapon")];
    if v.invocaciones.len() > 1 {
        ayuda.push(("X", "Summon"));
    }
    if v.apariencias.len() > 1 {
        ayuda.push(("LB/RB", "Appearance"));
    }
    ayuda.push(("B", "Back"));
    estilo::ayuda_sobre_mundo(ui, &dl, fonts, &lz, &ayuda, a0);
}
