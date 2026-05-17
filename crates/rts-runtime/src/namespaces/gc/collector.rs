//! GC collection — Paz et al. 2007 "Efficient On-the-Fly Cycle Collection".
//!
//! ## Modelo RC + Cycle Detection
//!
//! Cada handle tem um `strong_count: AtomicU32` e `buf_epoch: AtomicU32`.
//! O ciclo de vida é:
//!
//! 1. `alloc_entry` → strong=1, buf_epoch=0, color=Black.
//! 2. Codegen emite `rc_inc` quando um handle é copiado para nova variável.
//!    - rc_inc limpa buf_epoch → objeto não é mais candidato a ciclo.
//! 3. Codegen emite `rc_dec` quando uma variável sai de escopo.
//!    - rc→0: `free_handle` imediato (determinístico).
//!    - rc>0 e buf_epoch==0: grava epoch atual, empurra para `POSSIBLE_ROOTS`
//!      (coalescing O(1) — evita duplicatas sem dedup posterior).
//!    - rc>0 e buf_epoch!=0: coalesced, não re-enfileira.
//! 4. A cada `GC_TICK_INTERVAL` alocações: `collect_cycles()` aplica
//!    sliding view (Paz et al.) + mark_gray → scan → collect_white.
//!
//! ## Sliding View (Paz et al. 2007)
//!
//! Ao iniciar um ciclo de coleta, `advance_epoch()` retorna o snapshot_epoch
//! e incrementa o epoch global. Apenas objetos com `buf_epoch <= snapshot_epoch`
//! são processados neste ciclo — objetos enfileirados após o avanço ficam
//! para o próximo ciclo. Isso garante:
//!
//! - **Correção**: todo objeto buffered é processado em no máximo um ciclo
//!   posterior (sem starvation, diferente do Bacon-Rajan 2001).
//! - **Eficiência**: o conjunto de candidatos por ciclo é menor e bem definido.
//!
//! Portável: sem `SuspendThread`, sem scan de stack, sem UserStackMap,
//! sem dependências de arquitetura.

use super::handles::{
    Color, advance_epoch, children_of, clear_slot_buf_epoch, free_handle,
    live_handle_count, possible_roots, rc_dec_raw, rc_inc_raw, rc_strong_count,
    set_slot_color, slot_buf_epoch, slot_color,
};

// ─── Três fases do collector ──────────────────────────────────────────────────
//
// Mesmas fases do Bacon-Rajan, mas aplicadas apenas ao sliding view:
//   1. mark_gray(S)  — percorre S, decrementa rc dos filhos, colore Gray
//   2. scan(S)       — restaura rc dos filhos vivos (rc > 0 após mark_gray)
//   3. collect_white — libera o que ficou White (rc == 0 → parte de ciclo)

fn mark_gray(handle: u64) {
    if slot_color(handle) == Some(Color::Gray) {
        return;
    }
    set_slot_color(handle, Color::Gray);
    for child in children_of(handle) {
        rc_dec_raw(child);
        mark_gray(child);
    }
}

fn scan_gray(handle: u64) {
    if slot_color(handle) != Some(Color::Gray) {
        return;
    }
    if rc_strong_count(handle) > 0 {
        scan_black(handle);
    } else {
        set_slot_color(handle, Color::White);
        for child in children_of(handle) {
            scan_gray(child);
        }
    }
}

fn scan_black(handle: u64) {
    set_slot_color(handle, Color::Black);
    for child in children_of(handle) {
        rc_inc_raw(child);
        if slot_color(child) != Some(Color::Black) {
            scan_black(child);
        }
    }
}

fn collect_white(handle: u64, garbage: &mut Vec<u64>) {
    if slot_color(handle) == Some(Color::White) {
        set_slot_color(handle, Color::Black);
        for child in children_of(handle) {
            collect_white(child, garbage);
        }
        garbage.push(handle);
    }
}

/// Executa o cycle collector (Paz et al. 2007) com sliding view.
///
/// 1. Avança o epoch global → snapshot_epoch.
/// 2. Drena possible_roots, separando em:
///    - `view`: buf_epoch != 0 && buf_epoch <= snapshot_epoch (processar agora)
///    - `deferred`: buf_epoch != 0 && buf_epoch > snapshot_epoch (próximo ciclo)
///    - descarta: buf_epoch == 0 (já limpo por rc_inc ou ciclo anterior)
/// 3. Limpa buf_epoch dos candidatos do view (para permitir re-buffering).
/// 4. Aplica mark_gray → scan_gray → collect_white sobre o view.
/// 5. Devolve os deferred ao possible_roots.
///
/// Retorna número de handles liberados.
pub fn collect_cycles() -> usize {
    // Passo 1: sliding view — avança epoch e define snapshot.
    let snapshot_epoch = advance_epoch();

    // Passo 2: drena possible_roots, separação 3-way:
    // - view:     ep != 0 && ep <= snapshot_epoch  → processar neste ciclo
    // - deferred: ep != 0 && ep >  snapshot_epoch  → próximo ciclo
    // - discard:  ep == 0                          → rc_inc limpou, descarta
    //
    // partition() colocaria ep==0 em deferred → bounce infinito na fila.
    let (mut view, mut deferred) = (Vec::<u64>::new(), Vec::<u64>::new());
    {
        let mut guard = possible_roots()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        for h in std::mem::take(&mut *guard) {
            let ep = slot_buf_epoch(h);
            if ep == 0 {
                // descarta — rc_inc limpou buf_epoch; não é candidato
            } else if ep <= snapshot_epoch as u32 {
                view.push(h);
            } else {
                deferred.push(h);
            }
        }
    }

    // Passo 3: limpa buf_epoch do view (permite re-buffering futuro).
    for &h in &view {
        clear_slot_buf_epoch(h);
    }

    // Passo 4: três fases sobre o sliding view.
    for &h in &view {
        mark_gray(h);
    }
    for &h in &view {
        scan_gray(h);
    }
    let mut garbage: Vec<u64> = Vec::new();
    for &h in &view {
        collect_white(h, &mut garbage);
    }

    // Passo 5: devolve deferred ao possible_roots para o próximo ciclo.
    if !deferred.is_empty() {
        possible_roots()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .append(&mut deferred);
    }

    let freed = garbage.len();
    for h in garbage {
        free_handle(h);
    }
    freed
}

// ─── Extern ABI ──────────────────────────────────────────────────────────────

/// Roda o cycle collector Paz et al. 2007.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_GC_COLLECT(root: u64) -> i64 {
    let _ = root;
    collect_cycles() as i64
}

/// Alias para gc.collect() — mantém compatibilidade de ABI.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_GC_COLLECT_VEC(roots_vec: u64) -> i64 {
    let _ = roots_vec;
    collect_cycles() as i64
}

/// Passo incremental: roda o cycle collector.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_GC_COLLECT_DEBT() {
    collect_cycles();
}

/// Live handle count. Useful for benchmarks and leak detection.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_GC_LIVE_COUNT() -> i64 {
    live_handle_count() as i64
}

/// RC increment — chamado pelo codegen quando um handle é atribuído a variável.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_GC_RC_INC(handle: u64) {
    super::handles::rc_inc_handle(handle);
}

/// RC decrement — chamado pelo codegen quando uma variável sai de escopo.
/// Libera imediatamente se rc chega a 0; coalescing Paz et al. se cai mas não zera.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_GC_RC_DEC(handle: u64) {
    super::handles::rc_dec_handle(handle);
}

/// Executa o cycle collector explicitamente.
/// Retorna número de handles liberados.
#[unsafe(no_mangle)]
pub extern "C" fn __RTS_FN_NS_GC_COLLECT_CYCLES() -> i64 {
    collect_cycles() as i64
}
