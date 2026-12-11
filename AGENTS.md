# Regras Obrigatórias para Agentes (EasySound Pro)

Todo agente de código (Hermes, Copilot, Antigravity, etc.) **DEVE** seguir este checklist antes de qualquer `git commit`, `git push` ou abertura de PR neste repositório:

## 1. Validação Obrigatória Antes de Commit/Push
Nunca faça commit ou push sem executar **todos** os comandos abaixo e confirmar saída `0` (sem erros):

```bash
# 1. Frontend TypeScript + Vite
npm run build

# 2. Backend Rust (compilação + testes unitários)
cd src-tauri && cargo check --all-targets && cargo test
```

Se `Cargo.toml` foi alterado, atualize o `Cargo.lock` rodando `cargo check` e **commite o `Cargo.lock` atualizado** (o build do Arch Linux no CI usa `cargo build --release --locked`).

## 2. Regras de Compatibilidade e Qualidade
- **Serde retrocompatível:** todo campo novo em structs persistidas (`StripState`, `MasterState`, `MixerState`, `AppConfig`, `AudioTelemetry`) **DEVE** ter `#[serde(default)]` para não quebrar presets/configurações já salvos pelos usuários.
- **Testes nunca podem tocar `~/.config`:** testes unitários em `src-tauri/` devem usar `std::env::temp_dir()`, jamais sobrescrever ou apagar arquivos reais do usuário.
- **DSP em tempo real:** nunca alocar memória na heap dentro do loop de áudio (`engine.rs` / `audio/ai/*.rs`), nunca dividir por amostras instantâneas e sempre aplicar gate de silêncio + verificação `.is_finite()`.
- **Backend + Frontend juntos:** todo comando Tauri (`#[tauri::command]`) adicionado em `src-tauri/src/lib.rs` precisa ser exposto em `src/api/tauri.ts` e acessível na interface React.
- **Controles HTML corretos:** `<button role="switch">` usa `onClick`, nunca `onChange`.

## 3. Versionamento e Releases
- **Nunca crie tags `v*` automaticamente** nem dispare release sem confirmação explícita do usuário após o build passar.
- Ao atualizar a versão, sincronize **todos** os arquivos juntos:
  - `package.json` e `package-lock.json`
  - `src-tauri/Cargo.toml` e `src-tauri/Cargo.lock`
  - `src-tauri/tauri.conf.json`
  - `packaging/arch/PKGBUILD` e `packaging/arch/.SRCINFO`
