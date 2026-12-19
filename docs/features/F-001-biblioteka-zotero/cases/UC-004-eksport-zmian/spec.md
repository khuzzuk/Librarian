# UC-004 — Specyfikacja eksportu

[Intencja](intent.md)

Program jest połączony z kontem z prawem zapisu. Użytkownik zmienia dane biblioteczne w programie i zapisuje zmianę. Program przekazuje ją na konto.

- KA-01 — Po udanym eksporcie edycja tytułu lub tagów jest widoczna przy tej samej pozycji na koncie Zotero bez użycia „Odśwież”.

Przy nierozstrzygalnej kolejności edycji użytkownik wybiera zachowaną wersję w „Do poprawienia” zgodnie z [ADR-0020](../../../../adr/0020-konflikt-kolejnosci.md).

- KA-02 — Przy konflikcie eksport nowszej lokalnej wersji aktualizuje cały opis na koncie. Oczekujący eksport starszej wersji zachowuje nowszy opis na koncie.

- KA-03 — Zapis offline utrwala zmianę na dysku. Po odzyskaniu połączenia program automatycznie wznawia eksport do biblioteki osobistej, także po ponownym uruchomieniu. Przy konflikcie stosuje KA-02.
