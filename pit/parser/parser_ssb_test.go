package parser

import (
	"testing"

	"github.com/smogork/ISBD-MIMUW/pit/tests"
)

func TestSSBDenormalizedQueries(t *testing.T) {
	queries := tests.SSBQueries()

	for _, q := range queries {
		q := q
		t.Run(q.Name, func(t *testing.T) {
			_, err := ParseSQL(q.SQL)
			if err != nil {
				t.Fatalf("Cannot parse query %s: %v", q.Name, err)
			}
		})
	}
}
