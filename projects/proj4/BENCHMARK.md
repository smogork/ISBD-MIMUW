# Benchmark SSB - instrukcja wykonania

Benchmark SSB (Star Schema Benchmark) zawiera 13 zapytań analitycznych wykonywanych na zdenormalizowanej tabeli `lineorder_flat`.

## Struktura projektu

- **Zapytania**: `pit/tests/ssb_queries.go` - wszystkie 13 zapytań SSB (q1.1 - q4.3)
- **Schema tabeli**: `pit/tables/lineorder_flat/schema.txt` - 42 kolumny
- **Test poprawności**: `pit/tests/ssb_correctness_test.go` - walidacja outputu
- **Test wydajności**: `pit/tests/ssb_performance_test.go` - pomiary czasu wykonania

## Generowanie i przygotowanie danych

### Krok 1: Denormalizacja SSB star schema

TODO: Needs a data to fill it

## Uruchomienie benchmarku

### Test poprawności (walidacja outputu)

Test zawsze ładuje dane z tabeli `lineorder_flat` przed wykonaniem zapytań.

Uruchomienie testu:

```bash
cd pit/tests
go test -v -run TestSSBCorrectness -interface-version=2
```

Test wykonuje wszystkie 13 zapytań i weryfikuje ich output (docelowo porównanie z oczekiwanymi wynikami).

### Test wydajnościowy (pomiary czasu)

Wymagania:
- Tabela `lineorder_flat` musi istnieć w bazie danych
- Tabela musi zawierać wygenerowane dane

Uruchomienie testu:

```bash
cd pit/tests
go test -v -run TestSSBPerformance -interface-version=2
```

Test wykonuje każde zapytanie 5 razy i bierze minimalny czas. Wyświetla podsumowanie czasów dla wszystkich zapytań.

### Automatyczne utworzenie tabeli (bez danych)

Jeśli chcesz automatycznie utworzyć pustą tabelę `lineorder_flat` przed testami wydajnościowymi:

```bash
cd pit/tests
go test -v -run TestSSBPerformance -interface-version=2 -validation-schema
```

**Uwaga**: Flag `-validation-schema` tworzy tylko strukturę tabeli na podstawie `pit/tables/lineorder_flat/schema.txt`, ale nie ładuje danych. Dane muszą zostać wczytane osobno po denormalizacji.

## Źródła

- [ClickHouse SSB Documentation](https://clickhouse.com/docs/get-started/sample-datasets/star-schema)