# Drafts de post pra LinkedIn — RTS

Alinhado com a direção do Marcos + Drysius:

> **Ideia central:** abandonar o V8. Bundlers menores. Poder do Rust.
> **Manifesto:** JavaScript não precisa de um motor — pode virar a máquina.

Cada versão é uma forma diferente de contar a mesma história. Todas
cabem no limite do LinkedIn (~3000 chars), mobile-friendly, hook forte
na primeira linha.

---

## Versão A — Manifesto simples (recomendada — segue a fala do Drysius)

**E se JavaScript não precisasse de um motor?**

Toda vez que você roda um .ts ou .js, o caminho é o mesmo:

1. Instalar um runtime de 50MB+ (Node, Deno, Bun)
2. Esperar a máquina virtual aquecer
3. Torcer pro garbage collector não pausar na hora errada
4. Aceitar performance que sempre fica abaixo do que a máquina pode dar

A gente decidiu virar esse jogo de cabeça pra baixo.

Apresento o **RTS** — um compilador que pega seu TypeScript e cospe
um binário nativo direto. Sem V8. Sem Node. Sem JIT. Sem runtime
gigante. Um .exe de **3 KB** que roda sozinho.

**A ideia é simples:**

→ JS deixou de precisar de motor. Ele _vira_ código de máquina.
→ Tudo escrito em Rust por baixo — então você herda performance,
  segurança de memória e zero dependência externa
→ Bundle final é o tamanho de um ícone, não de uma aplicação inteira

E quando a gente mediu...

🦅 **Monte Carlo π (10M iterações):**
   • Node:    113.9 ms
   • Bun:      91.8 ms
   • **RTS:    16.9 ms** — 5× mais rápido que Bun

🦅 **HTTP server (req/s):**
   • Bun.serve: ~14k
   • **RTS:     29k** — 2× mais rápido

O compilador ainda faz uma coisa que nenhum runtime JS faz: ele _entende_
o seu loop. Quando você escreve um `for...of` sequencial puro, ele
detecta o padrão e paraleliza sozinho usando todos os núcleos da máquina.
Você escreve TS comum. Recebe paralelismo de graça.

É um experimento, é open source (MIT), e está em desenvolvimento aberto.
Hoje 1015 testes passam — classes, async/await, HTTPS, http_server, UI
nativa.

Se a ideia faz sentido pra você, dá uma olhada:

👉 github.com/UrubuCode/rts

#TypeScript #Rust #OpenSource #Compilers #Performance

---

## Versão B — Tom mais técnico (mesma narrativa, mais detalhe)

🦅 **TypeScript sem V8. Sem Node. Sem runtime.**

Estamos construindo o **RTS** — um compilador que transforma .ts em
binário nativo de verdade. A ideia central:

**JavaScript não precisa de um motor. Pode virar a máquina.**

**Como?**

Em vez de empacotar V8 (60MB+) ou gerar bytecode pra alguma VM, o RTS
usa Cranelift (o backend de codegen do Wasmtime) pra gerar código de
máquina direto a partir do AST. O runtime é escrito em Rust puro — sem
libuv, sem OpenSSL, sem schannel. HTTPS embarca rustls + Mozilla CAs
direto no binário.

Resultado: você compila um .ts e recebe um .exe de **~3 KB** que roda
em qualquer Windows/Linux/macOS sem instalar nada.

**Performance medida (mediana de 100 runs):**

| Bench | Bun | Node | **RTS** |
|---|---|---|---|
| Monte Carlo 10M | 91.8 ms | 113.9 ms | **16.9 ms** |
| Monte Carlo 8 threads | 147.6 ms | — | **30.3 ms** |
| HTTP req/s | ~14k | — | **29k** |

5× mais rápido que Bun em CPU-bound. 2× em HTTP. E sem warmup —
binário nativo não tem JIT pra esquentar.

**O truque interno mais bacana:** silent parallelism. O compilador
detecta padrões puros (`for...of`, `arr.map`, `arr.reduce`) e reescreve
pra rayon antes do codegen. Você escreve TS sequencial. Recebe todos
os núcleos da máquina. Sem mencionar thread em lugar nenhum.

**O que já roda:** 1015 testes da suíte TS, classes com dispatch virtual,
async/await sobre tokio, Function/Promise/Reflect/Proxy, http_server
via actix-web, UI via FLTK, big decimal de 30 dígitos.

Open source, MIT, workspace de 10 crates em Rust.

👉 github.com/UrubuCode/rts

#TypeScript #Rust #Cranelift #Compilers #SystemsProgramming

---

## Versão C — Curta e provocadora (engajamento amplo)

JavaScript não precisa de um motor.

Estamos provando isso.

🦅 **RTS** — TypeScript compilado direto pra binário nativo via
Cranelift, com runtime em Rust puro.

Sem V8. Sem Node. Sem JIT warmup.
Um .exe de **3 KB** que roda sozinho.

**Monte Carlo π — 10M iterações:**
→ Bun:  91.8 ms
→ **RTS: 16.9 ms** (5× mais rápido)

**HTTP server:**
→ Bun.serve: ~14k req/s
→ **RTS:     29k req/s** (2× mais rápido)

O compilador detecta padrões puros nos seus loops e paraleliza sozinho.
Você escreve TS. Recebe a máquina inteira.

1015 testes passando. Open source, MIT.

A pergunta é: por que toda linguagem dinâmica precisa de um runtime
gigante? Talvez não precise.

👉 github.com/UrubuCode/rts

#TypeScript #Rust #OpenSource

---

## Pontos da conversa (Marcos + Drysius) traduzidos pro post

| Ideia da conversa | Onde aparece no post |
|---|---|
| "Explicação simples" | Versão A abre com 4 passos numerados do estado atual + 3 bullets do RTS |
| "Abandonar o V8" | Primeira linha de todas as versões |
| "Bundlers menores" | "Bundle do tamanho de um ícone, não de uma aplicação" / "~3 KB" destacado |
| "Poder do Rust" | "Runtime escrito em Rust por baixo — herda performance, segurança de memória, zero dependência externa" |
| "Potencial da máquina pro JS" | "JS deixou de precisar de motor — ele vira a máquina" |
| "JS não precisa de motor" | Hook principal da versão A e C |

---

## Sugestões de publicação

**Recomendação:** publicar a **Versão A** primeiro. Ela é a mais alinhada
com a fala do Drysius ("abandonar a ideia que JavaScript precisa de um
motor"), tem narrativa clara, números fortes e CTA direto.

- **Melhor horário (BR):** terça a quinta, 9h–11h ou 17h–19h
- **Imagem:** screenshot da tabela "Bun vs Node vs RTS" do README
  (renderizada como PNG limpo) — post com mídia tem mais alcance
- **Truque de alcance:** colocar o link do GitHub no **primeiro comentário**,
  não no corpo. LinkedIn penaliza posts com link externo no body.
- **Carrossel alternativo (mais alcance):** quebrar a Versão A em 6 slides:
  1. "JavaScript não precisa de um motor."
  2. O problema (runtime de 50MB, JIT warmup, GC pause)
  3. A ideia (TS → binário nativo via Cranelift + Rust)
  4. Benchmark Monte Carlo (com gráfico)
  5. Benchmark HTTP (com gráfico)
  6. Silent parallelism + link no comentário
- **Follow-up:** se engajar, postar uma semana depois um "deep dive" técnico
  com a Versão B falando do silent parallelism — vira série.
