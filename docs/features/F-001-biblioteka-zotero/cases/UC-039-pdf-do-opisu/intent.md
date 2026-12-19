# Intencja — UC-039 Przypisanie PDF-u z folderu importowego do istniejącego opisu

## Potrzeba

Użytkownik [biblioteki](../../intent.md) ma w folderze importowym PDF publikacji, która ma już opis w bibliotece. Może to być pierwszy plik tej publikacji, kolejny plik (np. drugi tom, aneks, inny skan) albo lepsza wersja istniejącego pliku. Import z [UC-038](../UC-038-folder-importowy/intent.md) tworzy wyłącznie nowe opisy, więc dziś użytkownik musi ręcznie nadawać plikowi nazwę z sygnaturą i przenosić go do Katalogu.

Sytuacja uruchamiająca: użytkownik przegląda PDF-y w imporcie i rozpoznaje plik należący do znanego opisu albo ogląda opis w bibliotece i wie, że jego PDF czeka w folderze importowym.

## Oczekiwany rezultat

Użytkownik wybiera PDF i istniejący opis, w monicie decyduje o dodaniu pliku jako pierwszego lub kolejnego albo o podmianie wskazanego PDF-u. Po zatwierdzeniu plik znajduje się w Katalogu pod sygnaturą opisu, a podmieniony plik jest odłożony do podfolderu `bin` Katalogu. Opis bez sygnatury otrzymuje kolejny wolny numer.

## Zakres

Przypadek należy do [F-001 Biblioteka z Zotero](../../intent.md). Obejmuje przypisanie z wiersza importu i z menu Materiały dla zaznaczonego opisu. Nie obejmuje plików innych niż PDF, przypisywania kilku PDF-ów naraz ani zmiany metadanych opisu poza nadaniem brakującego numeru.
