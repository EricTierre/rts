# Drafts de post pra LinkedIn — RTS

Alinhado com a direção do Marcos + Drysius:

> **Eixo central:** trazer TypeScript pra nível de máquina. Linguagem de
> sistema com sintaxe de TS — acesso a memória, threads reais, atomics,
> ponteiros, ABI tipado. Sem motor, sem VM, sem JIT.
> **Manifesto:** JS pode ser baixo nível. Não precisa de runtime gigante
> entre o seu código e o processador.
> **Tom:** sem métricas. Falar que é rápido sem provar com tabela.
> **Estado:** projeto no início. Posicionar como experimento nascendo,
> convite pra acompanhar.

---

## Versão A — Manifesto simples (recomendada)

**E se TypeScript fosse uma linguagem de sistema?**

Hoje, escrever TS significa aceitar um pacote fechado:

1. Um runtime de dezenas de megabytes entre você e a máquina
2. Uma máquina virtual que precisa aquecer pra ficar rápida
3. Um garbage collector que decide quando pausar
4. Zero acesso a ponteiros, threads reais, memória de verdade

Se você precisa de mais controle, troca de linguagem. C, Rust, Go.

A gente decidiu testar outro caminho: e se TS pudesse descer até o
metal sem deixar de ser TS?

Estamos começando um experimento chamado **RTS** — um compilador que
pega seu TypeScript e cospe um binário nativo direto, com runtime em
Rust puro. Sem V8. Sem JIT. Sem máquina virtual.

**A ideia é simples:**

→ Você escreve TS comum. O compilador gera código de máquina direto.
→ Você ganha acesso a threads de verdade, atomics, buffers, ponteiros —
  o tipo de primitivo que sempre foi exclusivo de linguagens de sistema.
→ Tudo em Rust por baixo: performance, segurança de memória, zero
  dependência externa. O binário final é pequeno e roda sozinho.

E nos primeiros testes ele já se mostrou bem mais rápido que rodar em
cima de um runtime tradicional — porque não tem nada entre o seu código
e o processador.

Tem uma coisa que está nos animando: o compilador _entende_ o seu
loop. Quando você escreve um `for...of` sequencial puro, ele detecta o
padrão e paraleliza sozinho usando todos os núcleos da máquina. Você
escreve TS comum. Recebe paralelismo de graça.

Está no começo. Tem muito buraco pra fechar, muita ideia pra testar,
muito a quebrar e refazer. Mas a direção está clara — TypeScript não
precisa morar dentro de uma VM. Pode virar a máquina.

E a gente quer construir isso aberto, desde já.

👉 github.com/UrubuCode/rts

#TypeScript #Rust #OpenSource #SystemsProgramming

---

## Versão B — Tom mais técnico

🦅 **Estamos descendo TypeScript até o nível de máquina.**

Toda linguagem dinâmica hoje vive dentro de uma máquina virtual. V8,
SpiderMonkey, JavaScriptCore. É a única forma conhecida de fazer JS
rodar rápido — JIT inteligente em cima de um runtime grande.

A gente está testando outra hipótese: **e se TS pudesse ser linguagem
de sistema, no nível do C ou do Rust, mantendo a sintaxe que todo mundo
já conhece?**

Apresento o **RTS** — compilador que transforma .ts em binário nativo
de verdade. Cranelift gera código de máquina direto a partir do AST.
Runtime escrito em Rust puro. Sem libuv, sem OpenSSL, sem schannel.
HTTPS embarca rustls direto no binário.

O que o RTS expõe pro código TS:

→ **Threads reais** — `spawn/join` em cima de `std::thread`, não
  Workers via mensagem
→ **Atomics e locks** — `AtomicI64`, `Mutex`, `RwLock`, fences
→ **Ponteiros e buffers** — `Buffer` via Vec<u8>, leitura/escrita
  little-endian, copy_nonoverlapping
→ **ABI tipado sem boxing** — `i64`/`f64` em bits nativos, strings
  como `(ptr, len)`, handles `u64` opacos
→ **HandleTable shard-aware** — 32 shards lock-free pra escalar
  alocação em paralelo

E o compilador faz coisas que nenhum runtime JS faz: silent parallelism
(detecta `for...of` puro e reescreve pra rayon antes do codegen), tail
call optimization, intrinsics inline pra math, dispatch virtual real
em classes.

Nos primeiros benchmarks ele se mostrou bem mais rápido que Node ou
Bun — sem JIT warmup, sem GC pause, sem dispatch dinâmico nos hot
paths. Binário nativo não tem VM pra esquentar.

Está no início. Tem muita feature do JS pra cobrir, decisões de
arquitetura pra revisar, bugs pra caçar. Mas a direção está clara: TS
não precisa morar dentro de uma VM.

Open source, MIT, workspace em Rust.

👉 github.com/UrubuCode/rts

#TypeScript #Rust #Cranelift #SystemsProgramming #Compilers

---

## Versão C — Curta e provocadora

E se TypeScript fosse uma linguagem de sistema?

Estamos começando a testar isso.

🦅 **RTS** — TypeScript compilado direto pra binário nativo via
Cranelift, com runtime em Rust puro.

Sem V8. Sem Node. Sem JIT warmup.
Você escreve TS. Recebe acesso à máquina inteira.

Threads reais. Atomics. Ponteiros. Buffers. O tipo de coisa que sempre
foi exclusivo de C ou Rust — agora disponível no TS que você já sabe
escrever.

E o compilador detecta padrões puros nos seus loops e paraleliza
sozinho. Você não menciona thread. Ele acha sozinho.

Nos primeiros testes, bem mais rápido que rodar em Node ou Bun — porque
não tem nada entre o seu código e o processador.

Projeto no começo, aberto desde o primeiro dia. Open source, MIT.

A pergunta que estamos perseguindo: por que TypeScript precisa morar
dentro de uma máquina virtual? E se ele virar a máquina?

👉 github.com/UrubuCode/rts

#TypeScript #Rust #SystemsProgramming

---

## Pontos da conversa + nova direção (linguagem de sistema)

| Ideia | Onde aparece no post |
|---|---|
| "Explicação simples" | Versão A abre com 4 limitações do TS atual + 3 bullets do RTS |
| "Abandonar o V8" | "Sem V8. Sem JIT. Sem máquina virtual." |
| "Bundlers menores" | "Binário pequeno e roda sozinho" |
| "Poder do Rust" | "Tudo em Rust por baixo — performance, segurança de memória, zero dependência" |
| **"Linguagem nível de máquina"** (novo eixo) | Hook principal das 3 versões — "TS como linguagem de sistema" |
| Acesso baixo nível concreto | Versão B lista: threads reais, atomics, ponteiros, buffers, ABI tipado, HandleTable |
| "JS vira a máquina" | Fechamento da Versão A e C |
| Projeto no início | "Estamos começando", "primeiros testes", "está no começo", "vem acompanhar" |

---

## Por que esse eixo é mais forte

O framing anterior ("JS não precisa de motor") era negativo — tirar
algo. O novo framing ("TS vira linguagem de sistema") é positivo —
ganhar algo. Em comunicação, ganho gera mais engajamento que perda.

E é mais defensável tecnicamente: o RTS de fato expõe primitivos de
sistema que Bun/Node não expõem (atomics, fences, buffers raw, threads
reais, ABI tipado sem boxing). Esse é um diferencial real, não só
"mais rápido" — porque "mais rápido" alguém vai contestar; "te dá
acesso a threads reais" é literal.

---

## Sugestões de publicação

**Recomendação:** publicar a **Versão A** primeiro. Hook claro
("E se TypeScript fosse uma linguagem de sistema?"), problema bem
posto, solução clara, reconhece o estado inicial, termina convidando
pra acompanhar.

- **Melhor horário (BR):** terça a quinta, 9h–11h ou 17h–19h
- **Imagem:** logo do urubu de óculos (`assets/logo.png`) ou um print
  estiloso de `rts compile app.ts && ./app` no terminal. Post com mídia
  tem mais alcance.
- **Truque de alcance:** colocar o link do GitHub no **primeiro
  comentário**, não no corpo. LinkedIn penaliza link externo no body.
- **Carrossel alternativo:** quebrar a Versão A em 5 slides:
  1. "E se TypeScript fosse uma linguagem de sistema?"
  2. O problema (VM gigante, JIT warmup, GC, zero acesso à máquina)
  3. A ideia (TS → binário nativo + threads/atomics/buffers reais)
  4. Silent parallelism (compilador paraleliza seus loops sozinho)
  5. "Está nascendo. Vem acompanhar." + link no primeiro comentário
- **Follow-up:** quando amadurecer, postar um "deep dive" técnico com
  a Versão B mostrando código real usando atomics ou threads no TS.
  Vira série acompanhando a evolução.
