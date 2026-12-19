# Specyfikacja — UC-037 Zapis opisu do PDF

[Intencja](intent.md)

- KA-01 — Wybrać plik w dolnym pasku i otworzyć formularz. Formularz wskazuje pełną ścieżkę, współdzielenie pliku i porównuje istniejące pola z proponowanymi. Anulowanie kończy operację bez zapisu.
- KA-02 — Powiązany rozdział pobiera opis książki. Dla pojedynczego niepowiązanego dokumentu lub rozdziału pozostaje wybór źródła.
- KA-03 — Po zatwierdzeniu program zapisuje tytuł, autorów w kolejności opisu, streszczenie jako temat i tagi jako słowa kluczowe. Puste pola źródłowe zachowują dane PDF. Zapis obejmuje słownik PDF i XMP, w tym polskie litery.
- KA-04 — Praca odbywa się na kopii roboczej. Program weryfikuje zapis przed zastąpieniem pliku i odświeża pasek. Błąd lub zmiana pliku od otwarcia podglądu wymaga ponownego przygotowania zapisu.

- KA-05 — Po zapisaniu PDF zawiera kompletny opis bibliograficzny w XMP, w tym typ, role twórców i pola właściwe dla typu publikacji.
- KA-06 — Zaznacz kilka opisów, sprawdź listę plików i zatwierdź raz. Wspólny plik zapisuje się raz. Sprzeczne źródła i błędy są widoczne osobno.

KA-07 — Po zapisie pojedynczym i grupowym pasek ponownie odczytuje wybrany PDF. Dla wspólnego materiału pokazuje rekord zapisanej książki. Przy kilku plikach zachowuje wybór.
