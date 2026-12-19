# UC-007 — Specyfikacja kart czytnika

[Intencja](intent.md)

- KA-01 — Otwarcie dwóch różnych PDF-ów udostępnia je w osobnych kartach. Użytkownik może przejść do biblioteki i wrócić do każdego otwartego dokumentu.
- KA-02 — Po zamknięciu i ponownym zwykłym otwarciu PDF-u czytnik pokazuje ostatnio czytane miejsce w tym pliku. Dotyczy to również dwóch różnych PDF-ów przypisanych do tej samej publikacji.
- KA-03 — Otwarcie PDF-u z [wyniku wyszukiwania](../UC-001-otwarcie-trafienia/spec.md) pokazuje wybrane wystąpienie także wtedy, gdy zapamiętano inne miejsce lektury.

- KA-04 — Po ponownym uruchomieniu program automatycznie otwiera dostępne lokalne PDF-y, których karty były otwarte przy zamykaniu programu. Każdy wraca do własnej zapamiętanej pozycji. Karty zamknięte wcześniej pozostają zamknięte.

- KA-05 — Po odtworzeniu sesji aktywna jest karta wybrana przy zamknięciu programu, również jeśli była to biblioteka.
- KA-06 — Karta niedostępnego PDF-u pozostaje w sesji z komunikatem identyfikującym plik i możliwością ponowienia otwarcia. Jeśli była ostatnio aktywna, pozostaje wybrana.
