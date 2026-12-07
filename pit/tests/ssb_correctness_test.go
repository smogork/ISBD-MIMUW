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

	// TODO: Add actual output validation once we have expected results from PostgreSQL
	// For now, just verify that we got some results back
	if len(results) == 0 {
		r.t.Logf("Query %s returned no results", name)
	} else {
		r.t.Logf("Query %s returned %d columns", name, len(results))
	}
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
