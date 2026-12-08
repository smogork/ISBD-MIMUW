# Benchmark SSB - instrukcja wykonania

Benchmark SSB (Star Schema Benchmark) zawiera 13 zapytań analitycznych wykonywanych na zdenormalizowanej tabeli `lineorder_flat`.
Użyjemy go do sprawdzenia działania waszych baz danych. Uruchamiany on jest w dwóch trybach: sprawdzenia poprawności oraz wydajności

## Uruchomienie do sprawdzenia poprawności

W tym trybie działania uruchamiane jest 13 zapytań SSB, ale względem bardzo okrojonego zestawu danych.
W folderze `pit/tables/lineorder_flat` znajduje się 20000 wierszy z wygenerowanych danych SSB.
Test za każdym razem wykonuje ładowanie tych danych dla powtarzalności wyników.
Na końcu porównuje je z oczekiwanym wynikiem.

Uruchomienie testu:

```bash
cd pit/tests
go test -v -run TestSSBCorrectness -interface-version=2
```

## Uruchomienie do sprawdzenia wydajności

Ten tryb także wykonuje wszytskie 13 zapytań jak poprzedni.
W tym wypadku nie interesuje nas wynik samego zapytania, lecz czas jego wykonania.
Test oczekuje, że dane będą już załadowane w bazie i będzie istnieć tabela `lienorder_flat`.
Jest to zrealizowane w taki sposób, ponieważ łądowanie duzych zbiorów danych jest czasochłonne i lepiej wykorzystać jeden zbiór danych do wielokrotnego uruchomienia.

W repozytorium [ssb-dbgen](https://github.com/smogork/ssb-dbgen) znajduje się generator i skrypt do generowania danych do benchmarku w skali 1.
W pliku README.txt znajduje się instrukcja, jak go użyć.

```bash
cd pit/tests
go test -v -run TestSSBPerformance -interface-version=2
```

## Źródła

- [ClickHouse SSB Documentation](https://clickhouse.com/docs/get-started/sample-datasets/star-schema)