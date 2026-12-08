package tests

import (
	"context"
	"net/http"
	"testing"
	"time"

	"github.com/smogork/ISBD-MIMUW/pit"
	apiclient "github.com/smogork/ISBD-MIMUW/pit/client/openapi2"
	"github.com/stretchr/testify/require"
)

// ============================================================================
// SSB Correctness Test Runner
// ============================================================================

// SSBCorrectnessTestRunner manages SSB benchmark queries with output validation
type SSBCorrectnessTestRunner struct {
	t         *testing.T
	apiClient *apiclient.APIClient
	ctx       context.Context
}

// NewSSBCorrectnessTestRunner creates a new SSB correctness test runner
func NewSSBCorrectnessTestRunner(t *testing.T, apiClient *apiclient.APIClient, ctx context.Context) *SSBCorrectnessTestRunner {
	return &SSBCorrectnessTestRunner{
		t:         t,
		apiClient: apiClient,
		ctx:       ctx,
	}
}

// Run executes all SSB queries and validates their output
func (r *SSBCorrectnessTestRunner) Run() {
	queries := SSBQueries()

	for _, q := range queries {
		q := q
		RunTracked(r.t, q.Name, func(t *testing.T) {
			r.validateQuery(q.Name, q.SQL)
		})
	}
}

// validateQuery executes a query and validates its output
func (r *SSBCorrectnessTestRunner) validateQuery(name, sql string) {
	queryId, resp, err := SubmitSelectQuery(r.apiClient, r.ctx, sql)
	if err != nil {
		r.t.Fatalf("Failed to submit query %s: %v", name, err)
	}

	if resp.StatusCode != http.StatusOK {
		r.t.Fatalf("Query submission returned status %d for query %s", resp.StatusCode, name)
	}

	// Wait for completion
	query, err := WaitForQueryCompletion(r.apiClient, r.ctx, queryId, 30*time.Second)
	require.NoError(r.t, err, "Query should complete within timeout")

	if query.GetStatus() == apiclient.FAILED {
		problems, _ := GetQueryError(r.apiClient, r.ctx, queryId)
		r.t.Fatalf("Query failed unexpectedly: %+v", problems)
	}

	// Get results
	results, err := GetQueryResult(r.apiClient, r.ctx, queryId)
	require.NoError(r.t, err, "Should be able to get query results")

	// Validate against expected results
	expected, ok := SSBExpectedResults[name]
	if !ok {
		r.t.Logf("No expected results defined for query %s", name)
		return
	}

	// Check row count
	require.Equal(r.t, len(expected), len(results),
		"Query %s returned wrong number of rows (expected %d, got %d)",
		name, len(expected), len(results))

	// Check each row
	for i, expectedRow := range expected {
		if i >= len(results) {
			r.t.Fatalf("Query %s: missing expected row %d", name, i)
		}

		actualRow := results[i]
		require.Equal(r.t, len(expectedRow), len(actualRow),
			"Query %s row %d: wrong number of columns (expected %d, got %d)",
			name, i, len(expectedRow), len(actualRow))

		for j, expectedVal := range expectedRow {
			actualVal := actualRow[j]

			// Handle NULL values
			if expectedVal == nil {
				require.Nil(r.t, actualVal,
					"Query %s row %d col %d: expected NULL", name, i, j)
				continue
			}

			// Compare values with type conversion for numeric types
			switch expected := expectedVal.(type) {
			case int64:
				actualInt, ok := actualVal.(int64)
				require.True(r.t, ok,
					"Query %s row %d col %d: expected int64, got %T", name, i, j, actualVal)
				require.Equal(r.t, expected, actualInt,
					"Query %s row %d col %d: value mismatch", name, i, j)
			case string:
				actualStr, ok := actualVal.(string)
				require.True(r.t, ok,
					"Query %s row %d col %d: expected string, got %T", name, i, j, actualVal)
				require.Equal(r.t, expected, actualStr,
					"Query %s row %d col %d: value mismatch", name, i, j)
			default:
				require.Equal(r.t, expectedVal, actualVal,
					"Query %s row %d col %d: value mismatch", name, i, j)
			}
		}
	}

	r.t.Logf("Query %s: validated %d rows successfully", name, len(results))
}

// TestSSBCorrectness runs SSB benchmark queries and validates their output
func TestSSBCorrectness(t *testing.T) {
	RequireInterfaceVersion(t, 2)

	dbClient := pit.DbClient(BaseURL)
	ctx := context.Background()

	// Always load validation schema for correctness tests
	t.Log("Loading validation schema for lineorder_flat...")
	_ = SetupTestTable(t, dbClient, ctx, "lineorder_flat")
	LoadTestData(t, dbClient, ctx, "lineorder_flat")

	runner := NewSSBCorrectnessTestRunner(t, dbClient, ctx)
	runner.Run()
}
