package parser

import "testing"

/*
Denormalized with


CREATE TABLE lineorder_flat
ENGINE = MergeTree ORDER BY (LO_ORDERDATE, LO_ORDERKEY)
AS SELECT
    l.LO_ORDERKEY AS LO_ORDERKEY,
    l.LO_LINENUMBER AS LO_LINENUMBER,
    l.LO_CUSTKEY AS LO_CUSTKEY,
    l.LO_PARTKEY AS LO_PARTKEY,
    l.LO_SUPPKEY AS LO_SUPPKEY,
    l.LO_ORDERDATE AS LO_ORDERDATE,
    l.LO_ORDERPRIORITY AS LO_ORDERPRIORITY,
    l.LO_SHIPPRIORITY AS LO_SHIPPRIORITY,
    l.LO_QUANTITY AS LO_QUANTITY,
    l.LO_EXTENDEDPRICE AS LO_EXTENDEDPRICE,
    l.LO_ORDTOTALPRICE AS LO_ORDTOTALPRICE,
    l.LO_DISCOUNT AS LO_DISCOUNT,
    l.LO_REVENUE AS LO_REVENUE,
    l.LO_SUPPLYCOST AS LO_SUPPLYCOST,
    l.LO_TAX AS LO_TAX,
    l.LO_COMMITDATE AS LO_COMMITDATE,
    l.LO_SHIPMODE AS LO_SHIPMODE,
    c.C_NAME AS C_NAME,
    c.C_ADDRESS AS C_ADDRESS,
    c.C_CITY AS C_CITY,
    c.C_NATION AS C_NATION,
    c.C_REGION AS C_REGION,
    c.C_PHONE AS C_PHONE,
    c.C_MKTSEGMENT AS C_MKTSEGMENT,
    s.S_NAME AS S_NAME,
    s.S_ADDRESS AS S_ADDRESS,
    s.S_CITY AS S_CITY,
    s.S_NATION AS S_NATION,
    s.S_REGION AS S_REGION,
    s.S_PHONE AS S_PHONE,
    p.P_NAME AS P_NAME,
    p.P_MFGR AS P_MFGR,
    p.P_CATEGORY AS P_CATEGORY,
    p.P_BRAND AS P_BRAND,
    p.P_COLOR AS P_COLOR,
    p.P_TYPE AS P_TYPE,
    p.P_SIZE AS P_SIZE,
    p.P_CONTAINER AS P_CONTAINER,
    d.D_YEAR AS D_YEAR,
    d.D_YEARMONTHNUM AS D_YEARMONTHNUM,
    d.D_YEARMONTH AS D_YEARMONTH,
    d.D_WEEKNUMINYEAR AS D_WEEKNUMINYEAR
FROM lineorder AS l
INNER JOIN customer AS c ON c.C_CUSTKEY = l.LO_CUSTKEY
INNER JOIN supplier AS s ON s.S_SUPPKEY = l.LO_SUPPKEY
INNER JOIN part AS p ON p.P_PARTKEY = l.LO_PARTKEY
INNER JOIN date AS d ON d.D_DATEKEY = l.LO_ORDERDATE;

All queries according to https://clickhouse.com/docs/get-started/sample-datasets/star-schema
MOdified a little bit to be compatible with ISBD language
*/

const q1_1 = `SELECT
    sum(LO_EXTENDEDPRICE * LO_DISCOUNT)
FROM
    lineorder_flat
WHERE
    D_YEAR = 1993
    AND LO_DISCOUNT >= 1 
	AND LO_DISCOUNT <= 3
    AND LO_QUANTITY < 25;`

const q1_2 = `SELECT
    sum(LO_EXTENDEDPRICE * LO_DISCOUNT)
FROM
    lineorder_flat
WHERE
    D_YEARMONTH = 199401
    AND LO_DISCOUNT >= 4
    AND LO_DISCOUNT <= 6
    AND LO_QUANTITY >= 26
    AND LO_QUANTITY <= 35;`

const q1_3 = `SELECT
    sum(LO_EXTENDEDPRICE * LO_DISCOUNT)
FROM
    lineorder_flat
WHERE
    D_WEEKNUMINYEAR = 6
    AND D_YEAR = 1994
    AND LO_DISCOUNT >= 5 
    AND LO_DISCOUNT <= 7
    AND LO_QUANTITY >= 26
    AND LO_QUANTITY <= 35;`

const q2_1 = `SELECT
    sum(LO_REVENUE),
    D_YEAR,
    P_BRAND
FROM lineorder_flat
WHERE
    P_CATEGORY = 'MFGR#12'
    AND S_REGION = 'AMERICA'
GROUP BY
    D_YEAR,
    P_BRAND
ORDER BY
    D_YEAR,
    P_BRAND;`

const q2_2 = `SELECT
    sum(LO_REVENUE),
    D_YEAR,
    P_BRAND
FROM lineorder_flat
WHERE (P_BRAND = 'MFGR#2221' OR P_BRAND = 'MFGR#2222' OR P_BRAND = 'MFGR#2223' OR P_BRAND = 'MFGR#2224' OR P_BRAND = 'MFGR#2225' OR P_BRAND = 'MFGR#2226' OR P_BRAND = 'MFGR#2227' OR P_BRAND = 'MFGR#2228') 
	AND S_REGION = 'ASIA'
GROUP BY
    D_YEAR,
    P_BRAND
ORDER BY
    D_YEAR,
    P_BRAND;`

const q2_3 = `SELECT
    sum(LO_REVENUE),
    D_YEAR,
    P_BRAND
FROM lineorder_flat
WHERE P_BRAND = 'MFGR#2221' AND S_REGION = 'EUROPE'
GROUP BY
    D_YEAR,
    P_BRAND
ORDER BY
    D_YEAR,
    P_BRAND;`

const q3_1 = `SELECT
    C_NATION,
    S_NATION,
    D_YEAR,
    sum(LO_REVENUE)
FROM lineorder_flat
WHERE
    C_REGION = 'ASIA'
    AND S_REGION = 'ASIA'
    AND year >= 1992
    AND year <= 1997
GROUP BY
    C_NATION,
    S_NATION,
    D_YEAR
ORDER BY
    D_YEAR ASC,
    sum(LO_REVENUE) DESC;`

const q3_2 = `SELECT
    C_CITY,
    S_CITY,
    D_YEAR,
    sum(LO_REVENUE)
FROM lineorder_flat
WHERE
    C_NATION = 'UNITED STATES'
    AND S_NATION = 'UNITED STATES'
    AND year >= 1992
    AND year <= 1997
GROUP BY
    C_CITY,
    S_CITY,
    D_YEAR
ORDER BY
    D_YEAR ASC,
    sum(LO_REVENUE) DESC;`

const q3_3 = `SELECT
    C_CITY,
    S_CITY,
    D_YEAR,
    sum(LO_REVENUE)
FROM lineorder_flat
WHERE
    (C_CITY = 'UNITED KI1' OR C_CITY = 'UNITED KI5')
    AND (S_CITY = 'UNITED KI1' OR S_CITY = 'UNITED KI5')
    AND year >= 1992
    AND year <= 1997
GROUP BY
    C_CITY,
    S_CITY,
    D_YEAR
ORDER BY
    D_YEAR ASC,
    sum(LO_REVENUE) DESC;`

const q3_4 = `SELECT
    C_CITY,
    S_CITY,
    D_YEAR,
    sum(LO_REVENUE)
FROM lineorder_flat
WHERE
    (C_CITY = 'UNITED KI1' OR C_CITY = 'UNITED KI5')
    AND (S_CITY = 'UNITED KI1' OR S_CITY = 'UNITED KI5')
    AND D_YEARMONTH = 199712
GROUP BY
    C_CITY,
    S_CITY,
    D_YEAR
ORDER BY
    D_YEAR ASC,
    sum(LO_REVENUE) DESC;`

const q4_1 = `SELECT
    D_YEAR,
    C_NATION,
    sum(LO_REVENUE - LO_SUPPLYCOST)
FROM lineorder_flat
WHERE C_REGION = 'AMERICA' AND S_REGION = 'AMERICA' AND (P_MFGR = 'MFGR#1' OR P_MFGR = 'MFGR#2')
GROUP BY
    D_YEAR,
    C_NATION
ORDER BY
    D_YEAR ASC,
    C_NATION ASC;`

const q4_2 = `SELECT
    D_YEAR,
    S_NATION,
    P_CATEGORY,
    sum(LO_REVENUE - LO_SUPPLYCOST)
FROM lineorder_flat
WHERE
    C_REGION = 'AMERICA'
    AND S_REGION = 'AMERICA'
    AND (year = 1997 OR year = 1998)
    AND (P_MFGR = 'MFGR#1' OR P_MFGR = 'MFGR#2')
GROUP BY
    D_YEAR,
    S_NATION,
    P_CATEGORY
ORDER BY
    D_YEAR ASC,
    S_NATION ASC,
    P_CATEGORY ASC;`

const q4_3 = `SELECT
    D_YEAR,
    S_CITY,
    P_BRAND,
    sum(LO_REVENUE - LO_SUPPLYCOST)
FROM
    lineorder_flat
WHERE
    C_REGION = 'AMERICA'
    AND S_NATION = 'UNITED STATES'
    AND (year = 1997 OR year = 1998)
    AND P_CATEGORY = 'MFGR#14'
GROUP BY
    D_YEAR,
    S_CITY,
    P_BRAND
ORDER BY
    D_YEAR ASC,
    S_CITY ASC,
    P_BRAND ASC;`

func TestSSBDenormalizedQueries(t *testing.T) {
	var tests = []struct {
		query_name   string
		query_string string
	}{
		{"q1.1", q1_1},
		{"q1.2", q1_2},
		{"q1.3", q1_3},
		{"q2.1", q2_1},
		{"q2.2", q2_2},
		{"q2.3", q2_3},
		{"q3.1", q3_1},
		{"q3.2", q3_2},
		{"q3.3", q3_3},
		{"q3.4", q3_4},
		{"q4.1", q4_1},
		{"q4.2", q4_2},
		{"q4.3", q4_3},
	}

	for _, tt := range tests {
		_, err := ParseSQL(tt.query_string)
		if err != nil {
			t.Fatalf("Cannot parse query %s: %v", tt.query_name, err)
		}

		// Print parsed query
	}
}
