# UC-026 — Powiązanie opisów tej samej publikacji

[Specyfikacja](spec.md) · [Przydział numerów](../../../../adr/0009-przydzial-numerow.md)

- [x] Udostępnić rozstrzygnięcie w zgłoszeniu i powiązać je z oczekującym eksportem.
- [ ] KA-01 — Dla dwóch opisów o różnych tytułach wybrać wersję lokalną, zsynchronizować i sprawdzić treść, liczbę pozycji i identyfikator na koncie. Powtórzyć dla wyboru wersji z konta oraz po ponownym odświeżeniu.

- [x] KA-02 — Powtórzyć połączenie dla wyboru każdej z wersji. Sprawdzić treść bieżącą i historię także przy wcześniej wypełnionym limicie. Po odświeżeniu pominięty opis powinien występować w historii raz.

## Wynik sprawdzenia

KA-01 i KA-02 — `link_both_choices_under_remote_key_with_loser_in_last_five` sprawdził obie decyzje. Po ponownym odczycie bazy pozostaje jeden rekord. Test sprawdził pełny limit pięciu wersji, tytuł i tagi wersji pominiętej oraz kolejkę z bazą wersji zdalnej tylko po wyborze lokalnego opisu. Ponowienie decyzji kończy się przed zapisem. Wysłanie tej konkretnej kolejki do symulatora stanowi osobny krok odbioru KA-01.
