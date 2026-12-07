package tests

import (
	"context"
	"testing"
	"time"

	"github.com/smogork/ISBD-MIMUW/pit"
	apiclient "github.com/smogork/ISBD-MIMUW/pit/client/openapi2"
)

// ============================================================================
// SSB Performance Test Runner
// ============================================================================

// QueryTiming holds timing information for a single query execution
type QueryTiming struct {
	Name         string
	QueryID      string
	SubmitTime   time.Time
	CompleteTime time.Time
	Duration     time.Duration
}

// NewSSBPerformanceTestRunner creates a new SSB performance test runner
func NewSSBPerformanceTestRunner(t *testing.T, apiClient interface{}, ctx context.Context) *SSBPerformanceTestRunner {
	return &SSBPerformanceTestRunner{
		t:         t,
		apiClient: apiClient,
		ctx:       ctx,
	}
}

// SSBPerformanceTestRunner manages SSB benchmark queries with timing
type SSBPerformanceTestRunner struct {
	t         *testing.T
	apiClient interface{}
	ctx       context.Context
	timings   []QueryTiming
}

// Run executes all SSB queries sequentially and measures execution time
// Each query is executed 5 times and the minimum time is recorded
func (r *SSBPerformanceTestRunner) Run() {
	queries := SSBQueries()
	r.timings = make([]QueryTiming, 0, len(queries))

	const runsPerQuery = 5

	for _, q := range queries {
		q := q
		RunTracked(r.t, q.Name, func(t *testing.T) {
			var minTiming QueryTiming
			minTiming.Duration = time.Hour // Start with a large value

			for i := 0; i < runsPerQuery; i++ {
				timing := r.executeQuery(q.Name, q.SQL)
				if timing.Duration < minTiming.Duration {
					minTiming = timing
				}
			}

			r.timings = append(r.timings, minTiming)
			t.Logf("Query %s completed in %v (min of %d runs)", q.Name, minTiming.Duration, runsPerQuery)
		})
	}

	r.printTimingSummary()
}

// executeQuery submits a query and waits for completion, measuring time
func (r *SSBPerformanceTestRunner) executeQuery(name, sql string) QueryTiming {
	timing := QueryTiming{
		Name: name,
	}

	// Submit query
	queryId, _, err := SubmitSelectQuery(r.apiClient.(*pitClientWrapper).client, r.ctx, sql)
	if err != nil {
		r.t.Fatalf("Failed to submit query %s: %v", name, err)
	}
	timing.QueryID = queryId
	timing.SubmitTime = time.Now()

	// Wait for completion (busy wait)
	query, err := WaitForQueryCompletion(r.apiClient.(*pitClientWrapper).client, r.ctx, queryId, 60*time.Second)
	if err != nil {
		r.t.Fatalf("Query %s failed: %v", name, err)
	}

	timing.CompleteTime = time.Now()
	timing.Duration = timing.CompleteTime.Sub(timing.SubmitTime)

	if query.GetStatus() == "FAILED" {
		r.t.Errorf("Query %s completed with FAILED status", name)
	}

	return timing
}

// printTimingSummary prints a summary of all query execution times
func (r *SSBPerformanceTestRunner) printTimingSummary() {
	if len(r.timings) == 0 {
		return
	}

	r.t.Log("\n========================================")
	r.t.Log("     SSB QUERY TIMING SUMMARY")
	r.t.Log("========================================")

	var totalDuration time.Duration
	for _, timing := range r.timings {
		r.t.Logf("%-8s: %v", timing.Name, timing.Duration)
		totalDuration += timing.Duration
	}

	r.t.Log("----------------------------------------")
	r.t.Logf("TOTAL    : %v", totalDuration)
	r.t.Logf("Average  : %v", totalDuration/time.Duration(len(r.timings)))
	r.t.Log("========================================")
}

// pitClientWrapper wraps the API client for type safety
type pitClientWrapper struct {
	client *apiclient.APIClient
}

// TestSSBPerformance runs SSB benchmark queries with timing measurements
func TestSSBPerformance(t *testing.T) {
	RequireInterfaceVersion(t, 2)

	dbClient := pit.DbClient(BaseURL)
	ctx := context.Background()

	// Optionally load validation schema (create table and load data)
	if LoadValidationSchema {
		t.Log("Loading validation schema for lineorder_flat...")
		_ = SetupTestTable(t, dbClient, ctx, "lineorder_flat")
		LoadTestData(t, dbClient, ctx, "lineorder_flat")
	}

	wrapper := &pitClientWrapper{client: dbClient}
	runner := NewSSBPerformanceTestRunner(t, wrapper, ctx)
	runner.Run()
}
