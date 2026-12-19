# UC-032 Scalanie opisów

[Intencja](intent.md)

- KA-01 — W pierwszej wersji użytkownik wybiera „Scal opisy” dla pary i wskazuje, który z dwóch opisów zachowa swoją tożsamość w Zotero.
- KA-02 — Dla każdego różniącego się edytowalnego pola bibliograficznego użytkownik może wskazać wartość z dowolnego opisu. Anulowanie przed zapisem zachowuje oba opisy.
- KA-03 — Opis wynikowy otrzymuje wszystkie tagi i kolekcje obu publikacji. Wspólne przypisania występują raz.
- KA-04 — Drugi opis trafia do lokalnego kosza i po synchronizacji do kosza Zotero. Lokalne oznaczenie „scalono z…” wskazuje zachowany opis. Numer drugiego opisu pozostaje zarezerwowany w koszu.
- KA-05 — Przed zatwierdzeniem program pokazuje zmianę nazw przejmowanych plików. Zachowuje rozszerzenie i przydziela kolejny wolny wariant pod numerem zachowanego opisu. Gdy istnieją 0123.pdf i 0123a.pdf, plik 0456.pdf otrzymuje nazwę 0123b.pdf. Zajęte ścieżki są chronione przed nadpisaniem. Pliki pozostają lokalne.
- KA-06 — Ponowienie po przerwaniu operacji prowadzi do jednego scalenia i jednego przemianowania każdego pliku. Związek z drugim opisem pozwala [cofnąć scalenie](../UC-034-cofniecie-scalenia/spec.md).
- KA-07 — Gdy oba opisy mają własne katalogi materiałów, przed scaleniem program wskazuje obie ścieżki i prosi o ręczne uporządkowanie katalogów. Użytkownik może ponowić próbę po usunięciu konfliktu. Do tego czasu program nie zmienia opisów ani zasobów.
