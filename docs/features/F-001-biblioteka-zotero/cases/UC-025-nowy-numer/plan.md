# UC-025 — Nadanie nowego numeru po konflikcie

[Specyfikacja](spec.md) · [Przydział numerów](../../../../adr/0009-przydzial-numerow.md)

- [x] Udostępnić rozstrzygnięcie w zgłoszeniu i powiązać je z oczekującym eksportem.
- [ ] KA-01 — Przygotować dwie różne pozycje z numerem 0042 oraz zarezerwowany 0043. Przy wolnym 0044 użyć polecenia i sprawdzić na obu stronach dwie publikacje, ich numery i zniknięcie zgłoszenia.

- [ ] KA-02 — Dla 0042a.pdf wybrać lokalną publikację i przy nowym numerze 0044 sprawdzić nazwę 0044a.pdf, zawartość pliku i jego przypisanie. Powtórzyć od stanu początkowego dla pozycji z Zotero i sprawdzić nazwę 0042a.pdf oraz przypisanie.

- [ ] KA-03 — Przypisać 0042.pdf do pozycji z Zotero, a 0042a.pdf do lokalnej z nowym numerem 0044. Sprawdzić nazwy 0042.pdf i 0044a.pdf, zawartość obu plików oraz ich dostępność przy właściwych opisach po odświeżeniu.

- [ ] KA-04 — Otworzyć z konfliktu kolejno 0042.pdf i 0042a.docx. Wrócić do listy, sprawdzić nazwy i brak rozstrzygnięcia, następnie przypisać pliki różnym publikacjom.

## Wynik sprawdzenia

KA-01–KA-03 — `independent_choices_preserve_suffix_and_enable_export` sprawdził rezerwację 0043, wybór 0044, pozostawienie 0042 dla Zotero, zachowanie danych i sufiksu pliku oraz wznowienie kolejki. `new_material_or_updated_description_requires_fresh_choices` sprawdził odrzucenie nieaktualnej decyzji. KA-04 — podgląd każdego zasobu wywołuje zwykłe otwarcie materiału. Odbiór z uruchomieniem skojarzonej aplikacji wymaga wspólnego terminu.
