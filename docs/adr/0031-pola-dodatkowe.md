# 0031. Pola bibliograficzne spoza typu Zotero

Przyjęta na życzenie użytkownika. Osobna tabela wartości wymagałaby synchronizacji dwóch kopii rekordu. Zachowujemy rekord Zotero jako źródło danych i wersję bazową do sprawdzania konfliktów. Na karcie odwzorowujemy wpisy z pola extra na klucze z dołączonego schematu. Przy zapisie dedykowane pola otrzymują własności rekordu, a pozostałe wartości trafiają do nazwanych wierszy extra. Nieznane wiersze i sprzeczne wersje pozostają dostępne.
