# Specyfikacja — UC-010 Przypisanie dokumentu do kolekcji

[Intencja](intent.md)

Użytkownik wskazuje dokument i kolekcję docelową. Program zapisuje przypisanie i uruchamia eksport na konto Zotero.

- KA-01 — Po zapisie ta sama publikacja jest dostępna w każdej przypisanej kolekcji. Ponowienie przypisania daje pojedyncze członkostwo.

- KA-02 — Użytkownik może przeciągnąć wiersz tabeli na kolekcję docelową w drzewie. Gest dodaje przypisanie, zachowując wszystkie dotychczasowe.
- KA-03 — Po przeciągnięciu dokumentu z widoku [„bez kolekcji”](../UC-012-bez-kolekcji/spec.md) do pierwszej kolekcji dokument znika z tego widoku. Gdy był ostatni, znika także element drzewa.

- KA-04 — Przeciągnięcie grupy zaznaczonej w tabeli na kolekcję dodaje do niej wszystkie wybrane dokumenty, zachowując wcześniejsze przypisania. Każdy dokument występuje w docelowej kolekcji raz.

- KA-05 — Podczas przeciągania z tabeli nad kolekcją jej wiersz ma widoczną obwódkę. Przejście z kolekcji nadrzędnej na podkolekcję przenosi obwódkę. Po opuszczeniu celu lub zakończeniu gestu obwódka znika. Przypisanie następuje dopiero po upuszczeniu. Naciśnięcie Escape nad podkolekcją i późniejsze zwolnienie przycisku myszy zachowuje dotychczasowe przypisania.

- KA-06 — Podczas przeciągania publikacji półprzezroczysta kopia widocznego wiersza podąża za kursorem. Zachowuje układ kolumn, a nad drzewem widać cel upuszczenia. Przy zaznaczeniu grupowym podgląd pokazuje chwycony wiersz. Upuszczenie i anulowanie usuwają podgląd.
