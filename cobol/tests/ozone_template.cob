      *> Replays the ozone reference file (tests/data/ozone*.tsv) against the C library.
      *> Usage: ozone@BITS@ <table.tsv>   Exit code 0 when every row agrees.
      *> Columns: function a1 a2 a3 a4 error o scale x. A cell of the table functions is a
      *> comma list. A row whose two lists differ in length is skipped (the flat call table
      *> of RMCALL@BITS@ cannot carry it).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OZONE@BITS@.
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
       01 WS-PATH PIC X(256).
       01 WS-EOF PIC X VALUE "N".
       01 WS-F OCCURS 9 PIC X(600).
       01 WS-TOK PIC X(64).
       01 WS-NAME PIC X(40).
       01 WS-N BINARY-LONG.
       01 WS-I BINARY-LONG.
       01 WS-M1 BINARY-LONG.
       01 WS-M2 BINARY-LONG.
       01 WS-PTR BINARY-LONG.
       01 WS-LIST BINARY-LONG.
       01 WS-ARGS.
          05 WS-A @USAGE@ OCCURS 64.
       01 WS-BITS REDEFINES WS-ARGS.
          05 WS-B @BITTYPE@ OCCURS 64.
       01 WS-OUTS.
          05 WS-OUT @USAGE@ OCCURS 2.
       01 WS-RC BINARY-LONG.
       01 WS-KIND BINARY-LONG.
       01 WS-ROWS BINARY-LONG VALUE 0.
       01 WS-SKIP BINARY-LONG VALUE 0.
       01 WS-ERRS BINARY-LONG VALUE 0.
       01 WS-BAD BINARY-LONG VALUE 0.
       01 WS-EPS COMP-2.
       01 WS-Y COMP-2.
       01 WS-O COMP-2.
       01 WS-SCALE COMP-2.
       01 WS-D COMP-2.
       01 WS-TOL COMP-2.
       01 WS-FIELD PIC X(40).
       01 WS-WANT PIC X(40).
       01 WS-OK PIC X.
       PROCEDURE DIVISION.
           ACCEPT WS-PATH FROM COMMAND-LINE
           COMPUTE WS-EPS = 2 ** (0 - @MANT@)
           OPEN INPUT CASES
           PERFORM UNTIL WS-EOF = "Y"
              READ CASES AT END MOVE "Y" TO WS-EOF
              NOT AT END PERFORM ONE-LINE
              END-READ
           END-PERFORM
           CLOSE CASES
           DISPLAY "ozone@BITS@: rows=" WS-ROWS " error-rows=" WS-ERRS
              " skipped=" WS-SKIP " failed=" WS-BAD
           IF WS-BAD > 0 OR WS-ROWS = 0
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-LINE.
           IF CASE-LINE(1:1) = "#" OR CASE-LINE(1:9) = "function" & X"09"
              OR CASE-LINE = SPACES
              EXIT PARAGRAPH
           END-IF
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 9
              MOVE SPACES TO WS-F(WS-I)
           END-PERFORM
           UNSTRING CASE-LINE DELIMITED BY X"09" INTO
              WS-F(1) WS-F(2) WS-F(3) WS-F(4) WS-F(5) WS-F(6) WS-F(7)
              WS-F(8) WS-F(9)
           MOVE WS-F(1) TO WS-NAME
           MOVE 0 TO WS-N
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 64
              MOVE 0 TO WS-A(WS-I)
           END-PERFORM
           IF WS-NAME = "ozone_cross_section_interpolated"
              OR WS-NAME = "ozone_optical_depth_from_table"
              PERFORM LOAD-LISTS
              IF WS-M1 NOT = WS-M2
                 ADD 1 TO WS-SKIP
                 EXIT PARAGRAPH
              END-IF
              PERFORM VARYING WS-I FROM 4 BY 1 UNTIL WS-I > 5
                 IF WS-F(WS-I)(1:2) NOT = "- " AND WS-F(WS-I) NOT = SPACES
                    ADD 1 TO WS-N
                    MOVE WS-F(WS-I)(1:64) TO WS-TOK
                    PERFORM STORE-TOKEN
                 END-IF
              END-PERFORM
           ELSE
              PERFORM VARYING WS-I FROM 2 BY 1 UNTIL WS-I > 5
                 IF WS-F(WS-I)(1:2) NOT = "- " AND WS-F(WS-I) NOT = SPACES
                    ADD 1 TO WS-N
                    MOVE WS-F(WS-I)(1:64) TO WS-TOK
                    PERFORM STORE-TOKEN
                 END-IF
              END-PERFORM
           END-IF
           MOVE LOW-VALUES TO RM-ASTROOBS-ERROR-DETAIL
           MOVE 0 TO WS-OUT(1) WS-OUT(2)
           CALL STATIC "RMCALL@BITS@" USING WS-NAME WS-N WS-ARGS WS-OUTS
              RM-ASTROOBS-ERROR-DETAIL WS-RC
           ADD 1 TO WS-ROWS
           MOVE "Y" TO WS-OK
           IF WS-F(6)(1:2) = "- "
              PERFORM CHECK-VALUE
           ELSE
              ADD 1 TO WS-ERRS
              PERFORM CHECK-ERROR
           END-IF
           IF WS-OK = "N"
              ADD 1 TO WS-BAD
              IF WS-BAD <= 20
                 DISPLAY "FAIL " FUNCTION TRIM(WS-NAME) " " WS-F(2)(1:20) " " WS-F(4)(1:20) " " WS-F(5)(1:12) " " WS-F(6)(1:30) " rc=" WS-RC
                    " y=" WS-Y " o=" WS-O
              END-IF
           END-IF.
       STORE-TOKEN.
           EVALUATE FUNCTION TRIM(WS-TOK)
              WHEN "nan" MOVE @NAN@ TO WS-B(WS-N)
              WHEN "inf" MOVE @INF@ TO WS-B(WS-N)
              WHEN "-inf" MOVE @NINF@ TO WS-B(WS-N)
              WHEN OTHER
                 COMPUTE WS-A(WS-N) = FUNCTION NUMVAL-F(WS-TOK)
           END-EVALUATE.
       LOAD-LISTS.
           MOVE 0 TO WS-M1 WS-M2
           PERFORM VARYING WS-LIST FROM 2 BY 1 UNTIL WS-LIST > 3
              MOVE 1 TO WS-PTR
              PERFORM UNTIL WS-PTR > 600
                 OR WS-F(WS-LIST)(WS-PTR:1) = SPACE
                 MOVE SPACES TO WS-TOK
                 UNSTRING WS-F(WS-LIST) DELIMITED BY "," OR SPACE
                    INTO WS-TOK WITH POINTER WS-PTR
                 ADD 1 TO WS-N
                 IF WS-LIST = 2 ADD 1 TO WS-M1 ELSE ADD 1 TO WS-M2 END-IF
                 IF WS-N <= 48
                    PERFORM STORE-TOKEN
                 END-IF
              END-PERFORM
           END-PERFORM.
       CHECK-VALUE.
           IF WS-RC NOT = 0
              MOVE "N" TO WS-OK
              EXIT PARAGRAPH
           END-IF
           MOVE WS-OUT(1) TO WS-Y
           COMPUTE WS-O = FUNCTION NUMVAL-F(WS-F(7))
           COMPUTE WS-SCALE = FUNCTION NUMVAL-F(WS-F(8))
           IF WS-Y = WS-O
              MOVE 0 TO WS-D
           ELSE
              COMPUTE WS-D = FUNCTION ABS(WS-Y - WS-O)
           END-IF
           COMPUTE WS-TOL = 16 * WS-EPS * WS-SCALE
           IF WS-SCALE = 0
              IF WS-D > 0
                 MOVE "N" TO WS-OK
              END-IF
           ELSE
              IF WS-D > WS-TOL
                 MOVE "N" TO WS-OK
              END-IF
           END-IF.
       CHECK-ERROR.
           COMPUTE WS-KIND = FUNCTION MOD(WS-RC, 256)
           IF WS-F(6)(1:7) = "NoValue"
              IF WS-KIND NOT = RM-ASTROOBS-NO-VALUE
                 MOVE "N" TO WS-OK
              END-IF
              EXIT PARAGRAPH
           END-IF
           IF WS-KIND NOT = RM-ASTROOBS-INVALID-INPUT
              MOVE "N" TO WS-OK
              EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO WS-FIELD
           UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO WS-FIELD
           MOVE WS-F(6)(14:) TO WS-WANT
           IF WS-FIELD NOT = WS-WANT OR RM-DETAIL-CODE NOT = WS-RC
              MOVE "N" TO WS-OK
           END-IF.
       END PROGRAM OZONE@BITS@.
