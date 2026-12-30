---
type: issue
title: "Problemas"
description: "Problemas já encontrados no projeto, com causa e solução. Consulte ao encontrar um erro, antes da primeira tentativa de correção."
updated_at: 2026-12-30T21:06:23Z
---

# Problemas

Problemas já encontrados no projeto, com causa e solução. Consulte ao encontrar um erro, antes da primeira tentativa de correção.

Entradas criadas por `vostok memory add` e consultadas por `vostok memory search`. Não carregue este arquivo inteiro.

## ISS-001: Avisos vazios ou app quebrado com janelas layer shell do Tauri no Linux

- **Data:** 2026-12-30
- **Status:** resolvido
- **Tags:** linux, wayland, layer-shell, tauri, tao, gtk, sobreposição
- **Categoria:** interface
- **Assinatura:** called `Option::unwrap()` on a `None` value em `tao/src/platform_impl/linux/event_loop.rs`; ou janela presa à borda que só aparece na segunda exibição
- **Ambiente:** Linux com Wayland, tao 0.38, GTK 3.24, gtk-layer-shell 0.8.2, sway 1.9
- **Causa:** Dois defeitos. `set_ignore_cursor_events` da `tao` exige uma superfície, que a janela layer shell só ganha ao aparecer. E o GTK congela o desenho à espera de um novo tamanho, que o compositor não envia quando ele já é o pedido.
- **Solução:** Aplicar a região de entrada vazia pelo GTK (`input_shape_combine_region`), que a guarda até a janela aparecer. Pedir o tamanho com `set_size_request` antes da primeira exibição e, para mudar, `set_size_request` seguido de `resize(1, 1)`.
