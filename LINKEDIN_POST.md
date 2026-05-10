# Drafts de post pra LinkedIn — RTS

Alinhado com a direção do Marcos + Drysius:

> **Ideia central:** abandonar o V8. Bundlers menores. Poder do Rust.
> **Manifesto:** JavaScript não precisa de um motor — pode virar a máquina.
> **Tom:** sem métricas detalhadas. Falar que é mais rápido, sem provar
> com tabela.
> **Estado:** projeto no início. Posicionar como experimento que está
> nascendo, não como produto pronto. Convite pra acompanhar a jornada.

---

## Versão A — Manifesto simples (recomendada)

**E se JavaScript não precisasse de um motor?**

Toda vez que você roda um .ts ou .js, o caminho é o mesmo:

1. Instalar um runtime de dezenas de megabytes (Node, Deno, Bun)
2. Esperar a máquina virtual aquecer
3. Torcer pro garbage collector não pausar na hora errada
4. Aceitar uma performance que sempre fica abaixo do que a máquina pode dar

A gente decidiu virar esse jogo de cabeça pra baixo.

Estamos começando um experimento chamado **RTS** — um compilador que
pega seu TypeScript e cospe um binário nativo direto. Sem V8. Sem Node.
Sem JIT. Sem runtime gigante. Um executável pequeno que roda sozinho.

**A ideia é simples:**

→ JS deixa de precisar de motor. Ele _vira_ código de máquina.
→ Tudo escrito em Rust por baixo — então a gente herda performance,
  segurança de memória e zero dependência externa.
→ Bundle final é do tamanho de um ícone, não de uma aplicação inteira.

E nos primeiros testes ele já se mostrou bem mais rápido que rodar em
cima de um runtime tradicional — porque não tem nada entre o seu código
e o processador.

Tem outra coisa que está nos animando: o compilador _entende_ o seu
loop. Quando você escreve um `for...of` sequencial puro, ele detecta o
padrão e paraleliza sozinho usando todos os núcleos da máquina. Você
escreve TS comum. Recebe paralelismo de graça.

Está no começo. Tem muito buraco pra fechar, muita ideia pra testar,
muito a quebrar e refazer. Mas a direção está clara — e a gente quer
construir isso aberto, desde já.

Se a ideia faz sentido pra você, acompanha a jornada:

👉 github.com/UrubuCode/rts

#TypeScript #Rust #OpenSource #Compilers

---

## Versão B — Tom mais técnico

🦅 **Construindo um TypeScript sem V8. Sem Node. Sem runtime.**

Começamos um experimento chamado **RTS** — um compilador que transforma
.ts em binário nativo de verdade. A ideia central:

**JavaScript não precisa de um motor. Pode virar a máquina.**

**Como?**

Em vez de empacotar V8 (dezenas de megabytes) ou gerar bytecode pra
alguma VM, o RTS usa Cranelift (o backend de codegen do Wasmtime) pra
gerar código de máquina direto a partir do AST. O runtime é escrito em
Rust puro — sem libuv, sem OpenSSL, sem schannel. HTTPS embarca rustls
direto no binário.

Resultado: você compila um .ts e recebe um executável pequeno que roda
em qualquer Windows/Linux/macOS sem instalar nada.

E nos primeiros benchmarks ele se mostrou bem mais rápido que rodar em
Node ou Bun — sem JIT warmup, sem GC pause, sem dispatch dinâmico nos
hot paths. Binário nativo não tem máquina virtual pra esquentar.

**O detalhe interno que está nos animando mais:** silent parallelism.
O compilador detecta padrões puros (`for...of`, `arr.map`, `arr.reduce`)
e reescreve pra rayon antes do codegen. Você escreve TS sequencial.
Recebe todos os núcleos da máquina. Sem mencionar thread em lugar
nenhum.

Está no início. Tem muita feature do JS pra cobrir ainda, tem decisão
de arquitetura pra revisar, tem bug pra caçar. Mas a direção está
clara — e tudo está aberto desde já.

Open source, MIT, workspace em Rust. Vem acompanhar:

👉 github.com/UrubuCode/rts

#TypeScript #Rust #Cranelift #Compilers #SystemsProgramming

---

## Versão C — Curta e provocadora

JavaScript não precisa de um motor.

Estamos começando a provar isso.

🦅 **RTS** — TypeScript compilado direto pra binário nativo via
Cranelift, com runtime em Rust puro.

Sem V8. Sem Node. Sem JIT warmup.
Um executável pequeno que roda sozinho.

Nos primeiros testes, já se mostrou bem mais rápido que rodar em Node
ou Bun — porque não tem nada entre o seu código e a máquina.

O compilador detecta padrões puros nos seus loops e paraleliza sozinho.
Você escreve TS. Recebe a máquina inteira.

Projeto no começo, aberto desde o primeiro dia. Open source, MIT.

A pergunta que estamos perseguindo: por que toda linguagem dinâmica
precisa de um runtime gigante? E se não precisar?

Vem acompanhar:

👉 github.com/UrubuCode/rts

#TypeScript #Rust #OpenSource

---

## Pontos da conversa (Marcos + Drysius) traduzidos pro post

| Ideia da conversa | Onde aparece no post |
|---|---|
| "Explicação simples" | Versão A abre com 4 passos numerados do estado atual + 3 bullets do RTS |
| "Abandonar o V8" | Primeira linha de todas as versões |
| "Bundlers menores" | "Executável pequeno" / "do tamanho de um ícone" |
| "Poder do Rust" | "Runtime escrito em Rust por baixo — herda performance, segurança de memória, zero dependência externa" |
| "Potencial da máquina pro JS" | "JS deixa de precisar de motor — ele vira a máquina" / "não tem nada entre o seu código e o processador" |
| "JS não precisa de motor" | Hook principal da versão A e C |
| **Projeto no início** | "Estamos começando", "primeiros testes", "está no começo", "vem acompanhar a jornada" |

---

## Sugestões de publicação

**Recomendação:** publicar a **Versão A** primeiro. Ela é a mais
alinhada com a fala do Drysius ("abandonar a ideia que JavaScript
precisa de um motor"), tem narrativa clara, reconhece o estado inicial
do projeto e termina convidando pra acompanhar.

- **Melhor horário (BR):** terça a quinta, 9h–11h ou 17h–19h
- **Imagem:** logo do urubu de óculos (`assets/logo.png`) ou um print
  estiloso de `rts compile app.ts && ./app` no terminal. Post com mídia
  tem mais alcance.
- **Truque de alcance:** colocar o link do GitHub no **primeiro
  comentário**, não no corpo. LinkedIn penaliza posts com link externo
  no body.
- **Carrossel alternativo (mais alcance):** quebrar a Versão A em 5
  slides:
  1. "JavaScript não precisa de um motor."
  2. O problema (runtime gigante, JIT warmup, GC pause)
  3. A ideia (TS → binário nativo via Cranelift + Rust)
  4. Silent parallelism (compilador paraleliza seus loops sozinho)
  5. "Está nascendo. Vem acompanhar." + link no primeiro comentário
- **Follow-up:** quando o projeto amadurecer mais, postar um "deep
  dive" técnico com a Versão B + benchmarks reais — vira série
  acompanhando a evolução. Anunciar marcos pequenos ("hoje saiu X")
  funciona bem em LinkedIn pra projetos open source em fase inicial.
