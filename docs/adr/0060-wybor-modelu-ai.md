# ADR-0060 — Wybór lokalnego modelu AI przed generowaniem opisu

Status — przyjęty na podstawie prośby właściciela.  
Data — 2026-12-08

## Kontekst

Dotychczasowy pojedynczy model `Qwen2.5-VL-7B-Instruct` w [ADR 0030](0030-przenosna-instalacja.md) słabo radzi sobie z częścią publikacji w języku polskim i przy odczycie danych wydawniczych. Użytkownik potrzebuje możliwości wyboru przed generowaniem opisu między dwoma nowszymi modelami multimodalnymi mieszczącymi się w 12 GB VRAM.

## Rozważane opcje

1. Jednorazowa sztywna podmiana na jeden nowy model — brak możliwości bezpośredniego porównania wyników w aplikacji na tych samych PDF-ach.
2. Dowolne pliki GGUF z katalogu bez przypiętych sum — utrata weryfikacji integralności, brak automatycznego pobierania i ryzyko niedopasowania projektora `mmproj` lub flag rozumowania.
3. Lista wyboru dwóch przypiętych modeli (`Gemma 4 12B` oraz `Qwen3-VL 8B`) przechowywanych w `Data/Models`, z osobnym pobieraniem z kontrolą SHA-256 i zapamiętywaniem wyboru w `settings.json`.

## Decyzja i uzasadnienie

Przyjmujemy opcję 3. Aplikacja udostępnia listę wyboru dwóch przypiętych modeli lokalnych dla dołączonego `llama-server.exe`:

- **Gemma 4 12B** (`ggml-org/gemma-4-12B-it-GGUF`, rewizja `501d13dba70e3c02b1b12c78fd9e6b08ad413960`): `gemma-4-12B-it-Q4_0.gguf` oraz `mmproj-gemma-4-12B-it-Q8_0.gguf`, uruchamiany z `--reasoning off`, aby generować zwarty JSON bez śladu rozumowania.
- **Qwen3-VL 8B** (`Qwen/Qwen3-VL-8B-Instruct-GGUF`, rewizja `f982a07559d4a2f6c8744d840bf6fccab30eea96`): `Qwen3VL-8B-Instruct-Q4_K_M.gguf` oraz `mmproj-Qwen3VL-8B-Instruct-Q8_0.gguf`.

Oba modele pobierane są do `Data/Models` przez `Runtime/download-model.ps1 -Model <id>` ze sprawdzaniem rozmiaru i sum SHA-256. Wybór modelu zapisuje się w `settings.json` (`ai_model`, domyślnie `gemma4-12b`).

## Konsekwencje i powiązania

Użytkownik może pobrać i porównywać oba modele na tych samych PDF-ach bezpośrednio z formularza szkicu AI, zachowując przenośność i weryfikację plików z [ADR 0030](0030-przenosna-instalacja.md). Silnik w `Runtime` musi obsługiwać architektury `gemma4`, `qwen3vl` oraz przełącznik `--reasoning off` (spełnione przez `llama.cpp` build 12987). Powiązany plan: [UC-036 Opis publikacji z AI](../features/F-001-biblioteka-zotero/cases/UC-036-opis-ai/plan.md).
