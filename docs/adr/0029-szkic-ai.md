# 0029. Odczyt metadanych z wybranych stron

Przyjęta dla UC-036. Potrzeba odczytu skanów i tekstu uzasadnia jeden model multimodalny zamiast osobnych integracji OCR i ekstrakcji. Zgodnie z wyborem użytkownika aplikacja wywołuje lokalną Ollamę na 127.0.0.1, domyślnie Qwen2.5-VL 7B. Wybrane strony renderuje lokalnie Poppler. Przed wysłaniem użytkownik widzi dokładny materiał, a przed zapisem edytuje szkic. Konsekwencją jest zależność generowania od dostępu do usługi. Zapis używa istniejącej historii i kolejki Zotero.

Zastąpiona przez [ADR 0030](0030-przenosna-instalacja.md).
