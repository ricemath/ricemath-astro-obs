      *> Checks the COBOL -U entries (RMUNC64) against tests/data/uncertain_reference.tsv and the
      *> rules of the owner (covariance, exact inputs, errors, limits, corners).
      *> Usage: uncertain64 <tsv>   Exit code 0 when every check agrees.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN64.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO WS-PATH ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-LINE PIC X(1024).
       WORKING-STORAGE SECTION.
           COPY RMASTRO.
           COPY RMASTROU.
       01 WS-PATH PIC X(256).
       01 WS-EOF PIC X VALUE "N".
       01 WS-F PIC X(80) OCCURS 18.
       01 WS-PTR BINARY-LONG.
       01 WS-I BINARY-LONG.
       01 WS-J BINARY-LONG.
       01 WS-K BINARY-LONG.
       01 WS-N BINARY-LONG.
       01 WS-ROWS BINARY-LONG VALUE 0.
       01 WS-BAD BINARY-LONG VALUE 0.
       01 WS-WHAT PIC X(60).
       01 WS-PNAME PIC X(40).
       01 WS-PARGS.
          05 WS-PA COMP-2 OCCURS 64.
       01 WS-POUTS.
          05 WS-POUT COMP-2 OCCURS 2.
       01 WS-POUTB REDEFINES WS-POUTS.
          05 WS-PBITS BINARY-DOUBLE UNSIGNED OCCURS 2.
       01 WS-UBITS.
          05 WS-UB-V COMP-2.
       01 WS-UBITV REDEFINES WS-UBITS.
          05 WS-UBIT BINARY-DOUBLE UNSIGNED.
       01 WS-PDETAIL PIC X(208).
       01 WS-PRC BINARY-LONG.
       01 WS-BADBITS BINARY-DOUBLE UNSIGNED.
       01 WS-BADV REDEFINES WS-BADBITS COMP-2.
       01 WS-A COMP-2.
       01 WS-B COMP-2.
       01 WS-TINY COMP-2.
       01 WS-D COMP-2.
       01 WS-OK PIC X.
       01 WS-GMAX COMP-2.
       01 WS-VAR COMP-2.
       01 WS-GKEEP.
          05 WS-GK COMP-2 OCCURS 8.
       01 WS-SKEEP COMP-2.
       PROCEDURE DIVISION.
           ACCEPT WS-PATH FROM COMMAND-LINE
           PERFORM REPLAY-TABLE
           PERFORM COVARIANCE-RULES
           PERFORM INPUT-ERRORS
           PERFORM LIMIT-NOTE
           PERFORM CORNERS
           DISPLAY "uncertain64: rows=" WS-ROWS " failed=" WS-BAD
           IF WS-BAD = 0 AND WS-ROWS > 0
              DISPLAY "CONFORMANCE OK"
           ELSE
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       FAIL.
           ADD 1 TO WS-BAD
           DISPLAY "FAIL: " FUNCTION TRIM(WS-WHAT).
       CHECK-NEAR.
      *> |A - B| <= 1e-9 |B| + TINY
           COMPUTE WS-D = FUNCTION ABS(WS-A - WS-B)
           IF WS-D <= 0.000000001 * FUNCTION ABS(WS-B) + WS-TINY
              MOVE "Y" TO WS-OK
           ELSE
              MOVE "N" TO WS-OK
           END-IF
           IF WS-OK = "N"
              PERFORM FAIL
              DISPLAY "  a=" WS-A " b=" WS-B
           END-IF.
       CLEAR-INPUTS.
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 8
              MOVE 0 TO RMU-V(WS-I) RMU-U(WS-I) WS-GK(WS-I)
           END-PERFORM
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 64
              MOVE 0 TO RMU-R(WS-I) WS-PA(WS-I)
           END-PERFORM
           MOVE 0 TO RMU-HAS-CORR
           MOVE LOW-VALUES TO RM-ASTROOBS-ERROR-DETAIL.
       CALL-U.
           MOVE LOW-VALUES TO RM-ASTROOBS-ERROR-DETAIL
           CALL STATIC "RMUNC64" USING RMU-NAME RMU-PAIRS RMU-CORR
              RMU-HAS-CORR RMU-VALUE RMU-STD-DEV RMU-NOTE RMU-GRAD
              RMU-NOTE-TEXT RM-ASTROOBS-ERROR-DETAIL RMU-RC.
       REPLAY-TABLE.
           OPEN INPUT CASES
           PERFORM UNTIL WS-EOF = "Y"
              READ CASES AT END MOVE "Y" TO WS-EOF
              NOT AT END PERFORM ONE-ROW
              END-READ
           END-PERFORM
           CLOSE CASES.
       ONE-ROW.
           IF CASE-LINE(1:1) = "#" OR CASE-LINE = SPACES
              EXIT PARAGRAPH
           END-IF
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 18
              MOVE SPACES TO WS-F(WS-I)
           END-PERFORM
           MOVE 1 TO WS-PTR
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 18
              OR WS-PTR > 1024
              UNSTRING CASE-LINE DELIMITED BY X"09" INTO WS-F(WS-I)
                 WITH POINTER WS-PTR
           END-PERFORM
           PERFORM CLEAR-INPUTS
           MOVE WS-F(1) TO RMU-NAME WS-PNAME
           COMPUTE WS-N = FUNCTION NUMVAL(WS-F(2))
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > WS-N
              COMPUTE RMU-V(WS-I) = FUNCTION NUMVAL-F(WS-F(2 + WS-I))
              MOVE 1 TO RMU-U(WS-I)
              MOVE RMU-V(WS-I) TO WS-PA(WS-I)
           END-PERFORM
           PERFORM CALL-U
           IF RMU-RC = -1
              EXIT PARAGRAPH
           END-IF
           ADD 1 TO WS-ROWS
           MOVE WS-F(1) TO WS-WHAT
           IF RMU-RC NOT = 0
              MOVE "row status" TO WS-WHAT
              PERFORM FAIL
              EXIT PARAGRAPH
           END-IF
           CALL STATIC "RMCALL64" USING WS-PNAME WS-N WS-PARGS WS-POUTS
              WS-PDETAIL WS-PRC
           MOVE RMU-VALUE TO WS-UB-V
           IF WS-PRC NOT = 0 OR WS-UBIT NOT = WS-PBITS(1)
              MOVE "nominal value differs from the plain result"
                 TO WS-WHAT
              PERFORM FAIL
           END-IF
           MOVE 0 TO WS-GMAX WS-VAR
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > WS-N
              IF FUNCTION ABS(RMU-G(WS-I)) > WS-GMAX
                 COMPUTE WS-GMAX = FUNCTION ABS(RMU-G(WS-I))
              END-IF
           END-PERFORM
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > WS-N
              MOVE RMU-G(WS-I) TO WS-A
              COMPUTE WS-B = FUNCTION NUMVAL-F(WS-F(10 + WS-I))
              COMPUTE WS-TINY = 1.0E-14 * WS-GMAX + 1.0E-30
              MOVE "gradient" TO WS-WHAT
              PERFORM CHECK-NEAR
              COMPUTE WS-VAR = WS-VAR + WS-B * WS-B
           END-PERFORM
           MOVE RMU-STD-DEV TO WS-A
           COMPUTE WS-B = FUNCTION SQRT(WS-VAR)
           COMPUTE WS-TINY = 1.0E-14 * WS-B + 1.0E-30
           MOVE "std_dev" TO WS-WHAT
           PERFORM CHECK-NEAR.
       SET-OBSERVED.
      *> observed_magnitude(10, 0.2, 1.5) with deviations 0.1, 0.01, 0.05
           PERFORM CLEAR-INPUTS
           MOVE "observed_magnitude" TO RMU-NAME
           MOVE 10.0 TO RMU-V(1)
           MOVE 0.2 TO RMU-V(2)
           MOVE 1.5 TO RMU-V(3)
           MOVE 0.1 TO RMU-U(1)
           MOVE 0.01 TO RMU-U(2)
           MOVE 0.05 TO RMU-U(3).
       CALL-U-KEEP.
           PERFORM CALL-U
           IF RMU-RC NOT = 0
              MOVE "call in covariance rules" TO WS-WHAT
              PERFORM FAIL
           END-IF.
       COVARIANCE-RULES.
           PERFORM SET-OBSERVED
           PERFORM CALL-U
           MOVE "covariance base call" TO WS-WHAT
           IF RMU-RC NOT = 0
              PERFORM FAIL
              EXIT PARAGRAPH
           END-IF
           MOVE RMU-GRAD TO WS-GKEEP
           MOVE RMU-STD-DEV TO WS-SKEEP
           MOVE 0 TO WS-VAR
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
              COMPUTE WS-VAR = WS-VAR
                 + (WS-GK(WS-I) * RMU-U(WS-I)) ** 2
           END-PERFORM
           MOVE RMU-STD-DEV TO WS-A
           COMPUTE WS-B = FUNCTION SQRT(WS-VAR)
           MOVE 1.0E-30 TO WS-TINY
           MOVE "omitted matrix is identity" TO WS-WHAT
           PERFORM CHECK-NEAR
      *> identity matrix equals omission; then add correlations
           MOVE 1 TO RMU-HAS-CORR
           MOVE 1 TO RMU-R(1) RMU-R(5) RMU-R(9)
           PERFORM CALL-U-KEEP
           MOVE RMU-STD-DEV TO WS-A
           MOVE WS-SKEEP TO WS-B
           MOVE "identity matrix equals omission" TO WS-WHAT
           PERFORM CHECK-NEAR
           MOVE 0.5 TO RMU-R(2) RMU-R(4)
           MOVE -0.25 TO RMU-R(3) RMU-R(7)
           PERFORM CALL-U-KEEP
           MOVE 0 TO WS-VAR
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
              PERFORM VARYING WS-J FROM 1 BY 1 UNTIL WS-J > 3
                 COMPUTE WS-K = (WS-I - 1) * 3 + WS-J
                 COMPUTE WS-VAR = WS-VAR + WS-GK(WS-I) * WS-GK(WS-J)
                    * RMU-U(WS-I) * RMU-U(WS-J) * RMU-R(WS-K)
              END-PERFORM
           END-PERFORM
           MOVE RMU-STD-DEV TO WS-A
           COMPUTE WS-B = FUNCTION SQRT(WS-VAR)
           MOVE "correlated variance is the double sum" TO WS-WHAT
           PERFORM CHECK-NEAR
      *> exact inputs contribute zero
           MOVE 0 TO RMU-HAS-CORR
           MOVE 0 TO RMU-U(1) RMU-U(3)
           PERFORM CALL-U-KEEP
           MOVE RMU-STD-DEV TO WS-A
           COMPUTE WS-B = FUNCTION ABS(WS-GK(2)) * RMU-U(2)
           MOVE "exact inputs contribute zero" TO WS-WHAT
           PERFORM CHECK-NEAR
      *> all exact gives zero
           MOVE 0 TO RMU-U(2)
           PERFORM CALL-U-KEEP
           MOVE "all exact gives zero deviation" TO WS-WHAT
           IF RMU-RC NOT = 0 OR RMU-STD-DEV NOT = 0
              PERFORM FAIL
           END-IF.
       INPUT-ERRORS.
           PERFORM VARYING WS-J FROM 1 BY 1 UNTIL WS-J > 3
              PERFORM CLEAR-INPUTS
              MOVE "plate_scale" TO RMU-NAME
              MOVE 1000.0 TO RMU-V(1)
              EVALUATE WS-J
                 WHEN 1
                    MOVE -1.0 TO RMU-U(1)
                 WHEN 2
                    MOVE 9218868437227405312 TO WS-BADBITS
                    MOVE WS-BADV TO RMU-U(1)
                 WHEN 3
                    MOVE 9221120237041090560 TO WS-BADBITS
                    MOVE WS-BADV TO RMU-U(1)
              END-EVALUATE
              PERFORM CALL-U
              MOVE "bad std_dev names std_dev" TO WS-WHAT
              COMPUTE WS-K = RMU-RC / 256
              IF FUNCTION MOD(RMU-RC, 256) NOT = RM-ASTROOBS-INVALID-INPUT
                 OR WS-K NOT = 2
                 OR RM-DETAIL-FIELD(1:7) NOT = "std_dev"
                 PERFORM FAIL
              END-IF
           END-PERFORM
           PERFORM CLEAR-INPUTS
           MOVE "plate_scale" TO RMU-NAME
           MOVE -1.0 TO RMU-V(1)
           PERFORM CALL-U
           MOVE "invalid nominal names the input" TO WS-WHAT
           IF FUNCTION MOD(RMU-RC, 256) NOT = RM-ASTROOBS-INVALID-INPUT
              OR RM-DETAIL-FIELD(1:12) NOT = "focal_length"
              PERFORM FAIL
           END-IF
           PERFORM CLEAR-INPUTS
           MOVE "no_such_function" TO RMU-NAME
           PERFORM CALL-U
           MOVE "unknown function" TO WS-WHAT
           IF RMU-RC NOT = -1
              PERFORM FAIL
           END-IF.
       LIMIT-NOTE.
           PERFORM CLEAR-INPUTS
           MOVE "plate_scale" TO RMU-NAME
           MOVE 1.0 TO RMU-V(1)
           MOVE 0.8 TO RMU-U(1)
           PERFORM CALL-U
           MOVE "near_limit text names the input" TO WS-WHAT
           IF RMU-RC NOT = 0
              OR RMU-NOTE-TEXT NOT = "near_limit: focal_length"
              OR FUNCTION MOD(RMU-NOTE, 256) NOT = RMU-NOTE-NEAR-LIMIT
              PERFORM FAIL
           END-IF
           MOVE 1000.0 TO RMU-V(1)
           MOVE 1.0 TO RMU-U(1)
           PERFORM CALL-U
           MOVE "no note far from the limit" TO WS-WHAT
           IF RMU-RC NOT = 0 OR RMU-NOTE NOT = 0
              OR RMU-NOTE-TEXT NOT = "no report"
              PERFORM FAIL
           END-IF
      *> either side of the limit: v - 2 s just outside and just inside
           MOVE 1.0 TO RMU-V(1)
           MOVE 0.51 TO RMU-U(1)
           PERFORM CALL-U
           MOVE "just outside the interval gives a note" TO WS-WHAT
           IF RMU-RC NOT = 0 OR RMU-NOTE = 0
              PERFORM FAIL
           END-IF
           MOVE 0.49 TO RMU-U(1)
           PERFORM CALL-U
           MOVE "just inside the interval gives no note" TO WS-WHAT
           IF RMU-RC NOT = 0 OR RMU-NOTE NOT = 0
              PERFORM FAIL
           END-IF.
       CORNERS.
           PERFORM CLEAR-INPUTS
           MOVE "airmass_spherical" TO RMU-NAME
           MOVE 1.5707963267948966 TO RMU-V(1)
           MOVE 0.000001 TO RMU-U(1)
           MOVE 758.0 TO RMU-V(2)
           PERFORM CALL-U
           MOVE "corner succeeds with near_limit naming zenith"
              TO WS-WHAT
           IF RMU-RC NOT = 0 OR RMU-NOTE-TEXT NOT = "near_limit: zenith"
              OR RMU-STD-DEV NOT > 0
              PERFORM FAIL
           END-IF
           PERFORM CLEAR-INPUTS
           MOVE "magnitude_sum" TO RMU-NAME
           MOVE 5.0 TO RMU-V(1) RMU-V(2)
           MOVE 0.01 TO RMU-U(1) RMU-U(2)
           PERFORM CALL-U
           MOVE "equal slopes at the seam give a deviation" TO WS-WHAT
           IF RMU-RC NOT = 0 OR RMU-STD-DEV NOT > 0
              PERFORM FAIL
           END-IF
           PERFORM CLEAR-INPUTS
           MOVE "airmass_spherical" TO RMU-NAME
           MOVE -1.0 TO RMU-V(1)
           MOVE 758.0 TO RMU-V(2)
           MOVE 12345.0 TO RMU-VALUE
           PERFORM CALL-U
           MOVE "failing call leaves the result unchanged" TO WS-WHAT
           IF RMU-RC = 0 OR RMU-VALUE NOT = 12345.0
              PERFORM FAIL
           END-IF.
