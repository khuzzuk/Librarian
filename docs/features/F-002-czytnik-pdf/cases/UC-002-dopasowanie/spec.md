# UC-002 — Odnalezienie materiałów publikacji

[Intencja](intent.md)

- KA-01 — Numer katalogowy ma cztery cyfry, z zachowaniem zer wiodących. Pierwszeństwo ma numer z pola „Miejsce w archiwum”. Gdy pole jest puste, program korzysta ze starszego zapisu w abstrakcie, o ile jego pierwsze cztery znaki są cyframi. Numeracja zaczyna się od 0001.
- KA-02 — Dla numeru 1234 publikacja udostępnia pliki 1234.pdf, 1234a.pdf, 1234b.pdf, jeśli istnieją. Każdy otwiera się w czytniku z obecnego miejsca na dysku.

- KA-03 — Dopasowanie obejmuje tylko bezpośrednią zawartość wskazanego katalogu głównego. Nazwa katalogu materiałów to sam numer, np. 0001. Nazwa pliku składa się z numeru, opcjonalnej litery i rozszerzenia, np. 0001.pdf lub 0001a.docx.

- KA-04 — Nieprawidłowa, niepusta wartość pola „Miejsce w archiwum” powoduje błąd wskazujący pole do poprawienia. Numer z abstraktu ma zastosowanie wyłącznie przy pustym polu.
- KA-05 — Gdy różne publikacje mają ten sam ustalony numer, każda otrzymuje oznaczenie konfliktu tego numeru.

- KA-06 — Nowe materiały we wskazanym katalogu pojawiają się w bibliotece po kliknięciu „Odśwież”. Samo dodanie pliku na dysku nie odświeża widoku.
