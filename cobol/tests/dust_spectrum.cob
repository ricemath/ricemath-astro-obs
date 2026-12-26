      *> Replays tests/data/spectrum.tsv against the C library through RMCALL64, then checks the
      *> dust functions (identities that need no typed value) and one invalid input for each of the
      *> 16 dust and spectrum functions. Usage: dust_spectrum <spectrum.tsv>
      *> Expected last line: DUST SPECTRUM OK
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DUST-SPECTRUM.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT CASES ASSIGN TO WS-PATH ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD CASES.
       01 CASE-LINE PIC X(512).
       WORKING-STORAGE SECTION.
           COPY RMASTRO.
       01 WS-PATH PIC X(256).
       01 WS-EOF PIC X VALUE "N".
       01 WS-F OCCURS 6 PIC X(64).
       01 WS-NAME PIC X(40).
       01 WS-TXT PIC X(80).
       01 WS-N BINARY-LONG.
       01 WS-J BINARY-LONG.
       01 WS-OFF BINARY-LONG.
       01 WS-I BINARY-LONG.
       01 WS-ARGS.
          05 WS-A COMP-2 OCCURS 64.
       01 WS-OUTS.
          05 WS-OUT COMP-2 OCCURS 2.
       01 WS-RC BINARY-LONG.
       01 WS-ROWS BINARY-LONG VALUE 0.
       01 WS-BAD BINARY-LONG VALUE 0.
       01 WS-Y COMP-2.
       01 WS-W COMP-2.
       01 WS-D COMP-2.
       01 WS-SCALE COMP-2.
       01 WS-SAVE COMP-2.
       PROCEDURE DIVISION.
           ACCEPT WS-PATH FROM COMMAND-LINE
           OPEN INPUT CASES
           PERFORM UNTIL WS-EOF = "Y"
              READ CASES AT END MOVE "Y" TO WS-EOF
              NOT AT END PERFORM ONE-LINE
              END-READ
           END-PERFORM
           CLOSE CASES
           DISPLAY "spectrum replay: rows=" WS-ROWS " failed=" WS-BAD
           IF WS-ROWS < 100
              ADD 1 TO WS-BAD
           END-IF
           PERFORM DUST-CHECKS
           PERFORM INVALID-CHECKS
           IF WS-BAD = 0
              DISPLAY "DUST SPECTRUM OK"
           ELSE
              DISPLAY "DUST SPECTRUM FAILED " WS-BAD
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-LINE.
           IF CASE-LINE(1:1) = "#" OR CASE-LINE(1:9) = "function" & X"09"
              OR CASE-LINE = SPACES
              EXIT PARAGRAPH
           END-IF
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 6
              MOVE SPACES TO WS-F(WS-I)
           END-PERFORM
           UNSTRING CASE-LINE DELIMITED BY X"09" INTO
              WS-F(1) WS-F(2) WS-F(3) WS-F(4) WS-F(5) WS-F(6)
           MOVE WS-F(1) TO WS-NAME
           MOVE 0 TO WS-N
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 64
              MOVE 0 TO WS-A(WS-I)
           END-PERFORM
           MOVE 1 TO WS-OFF
           EVALUATE WS-NAME
              WHEN "air_refractivity"
              WHEN "air_wavelength_from_vacuum"
              WHEN "vacuum_wavelength_from_air"
              WHEN "velocity_from_redshift"
                 PERFORM SELECTOR
                 MOVE 3 TO WS-I
                 PERFORM READ-FIELD
                 MOVE 2 TO WS-N
              WHEN "velocity_from_wavelength"
                 PERFORM SELECTOR
                 MOVE 3 TO WS-I
                 PERFORM READ-FIELD
                 MOVE 4 TO WS-I
                 PERFORM READ-FIELD
                 MOVE 3 TO WS-N
              WHEN "k_correction_power_law"
                 MOVE 2 TO WS-OFF
                 MOVE 3 TO WS-I
                 PERFORM READ-FIELD
                 MOVE 4 TO WS-I
                 PERFORM READ-FIELD
                 MOVE 2 TO WS-N
              WHEN OTHER
                 MOVE 2 TO WS-OFF
                 MOVE 3 TO WS-I
                 PERFORM READ-FIELD
                 MOVE 4 TO WS-I
                 PERFORM READ-FIELD
                 MOVE 5 TO WS-I
                 PERFORM READ-FIELD
                 MOVE 3 TO WS-N
           END-EVALUATE
           MOVE LOW-VALUES TO RM-ASTROOBS-ERROR-DETAIL
           MOVE 0 TO WS-OUT(1)
           CALL STATIC "RMCALL64" USING WS-NAME WS-N WS-ARGS WS-OUTS
              RM-ASTROOBS-ERROR-DETAIL WS-RC
           ADD 1 TO WS-ROWS
           MOVE WS-OUT(1) TO WS-Y
           MOVE WS-F(6) TO WS-TXT
           PERFORM PARSE-EXPECTED
           COMPUTE WS-D = FUNCTION ABS(WS-Y - WS-W)
           COMPUTE WS-SCALE = FUNCTION ABS(WS-W)
           IF WS-SCALE < 0.000000000001
              MOVE 0.000000000001 TO WS-SCALE
           END-IF
           IF WS-RC NOT = 0 OR WS-D > 0.0000000000001 * WS-SCALE
              ADD 1 TO WS-BAD
              IF WS-BAD <= 20
                 DISPLAY "FAIL " FUNCTION TRIM(WS-NAME) " " WS-F(2)
                    " rc=" WS-RC " got=" WS-Y " want=" WS-W
              END-IF
           END-IF.
       SELECTOR.
      *> The choices are named in the copybook: the table spells them as words.
           EVALUATE WS-F(2)
              WHEN "ciddor" MOVE RM-AIR-CIDDOR-1996 TO WS-A(1)
              WHEN "peck" MOVE RM-AIR-PECK-REEDER TO WS-A(1)
              WHEN "edlen" MOVE RM-AIR-EDLEN-1953 TO WS-A(1)
              WHEN "iugg" MOVE RM-AIR-IUGG-1999 TO WS-A(1)
              WHEN "radio" MOVE RM-VELOCITY-RADIO TO WS-A(1)
              WHEN "optical" MOVE RM-VELOCITY-OPTICAL TO WS-A(1)
              WHEN OTHER MOVE RM-VELOCITY-RELATIVISTIC TO WS-A(1)
           END-EVALUATE.
       READ-FIELD.
      *> Reads field WS-I of the row into input WS-I - WS-OFF.
           MOVE SPACES TO WS-TXT
           STRING FUNCTION TRIM(WS-F(WS-I)) X"00"
              DELIMITED BY SIZE INTO WS-TXT
           COMPUTE WS-J = WS-I - WS-OFF
           CALL "sscanf" USING WS-TXT Z"%lf" WS-A(WS-J).
       PARSE-EXPECTED.
           MOVE SPACES TO WS-TXT
           STRING FUNCTION TRIM(WS-F(6)) X"00" DELIMITED BY SIZE INTO WS-TXT
           CALL "sscanf" USING WS-TXT Z"%lf" WS-W.
       CALL-IT.
           MOVE LOW-VALUES TO RM-ASTROOBS-ERROR-DETAIL
           MOVE 0 TO WS-OUT(1)
           CALL STATIC "RMCALL64" USING WS-NAME WS-N WS-ARGS WS-OUTS
              RM-ASTROOBS-ERROR-DETAIL WS-RC.
       EXPECT-INVALID.
           IF FUNCTION MOD(WS-RC, 256) NOT = RM-ASTROOBS-INVALID-INPUT
              ADD 1 TO WS-BAD
              DISPLAY "FAIL invalid input expected: "
                 FUNCTION TRIM(WS-NAME) " rc=" WS-RC
           END-IF.
       EXPECT-OK.
           IF WS-RC NOT = 0
              ADD 1 TO WS-BAD
              DISPLAY "FAIL status 0 expected: "
                 FUNCTION TRIM(WS-NAME) " rc=" WS-RC
           END-IF.
       DUST-CHECKS.
      *> Both CCM curves give 1 at x = 1.82 (wavelength 1 / 1.82 um) for each R_V.
           MOVE "dust_extinction_ratio" TO WS-NAME
           MOVE 3 TO WS-N
           MOVE RM-CURVE-CCM89 TO WS-A(1)
           COMPUTE WS-A(2) = 1 / 1.82
           MOVE 3.1 TO WS-A(3)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           IF FUNCTION ABS(WS-OUT(1) - 1) > 0.000000000001
              ADD 1 TO WS-BAD
              DISPLAY "FAIL ccm89 ratio " WS-OUT(1)
           END-IF
           MOVE RM-CURVE-CCM89-ODONNELL94 TO WS-A(1)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           IF FUNCTION ABS(WS-OUT(1) - 1) > 0.000000000001
              ADD 1 TO WS-BAD
              DISPLAY "FAIL odonnell94 ratio " WS-OUT(1)
           END-IF
      *> The Calzetti coefficient at 0.55 um is near its R_V (4.05).
           MOVE "dust_extinction_coefficient" TO WS-NAME
           MOVE RM-CURVE-CALZETTI00 TO WS-A(1)
           MOVE 0.55 TO WS-A(2)
           MOVE 4.05 TO WS-A(3)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           IF FUNCTION ABS(WS-OUT(1) - 4.05) > 0.01
              ADD 1 TO WS-BAD
              DISPLAY "FAIL calzetti coefficient " WS-OUT(1)
           END-IF
      *> A = R_V * E(B-V) * ratio, and the flux correction by A then by -A comes back.
           MOVE "dust_extinction_magnitude" TO WS-NAME
           MOVE 4 TO WS-N
           MOVE RM-CURVE-CCM89 TO WS-A(1)
           MOVE 0.5 TO WS-A(2)
           MOVE 3.1 TO WS-A(3)
           MOVE 0.3 TO WS-A(4)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           MOVE WS-OUT(1) TO WS-SAVE
           IF WS-SAVE <= 0
              ADD 1 TO WS-BAD
              DISPLAY "FAIL magnitude " WS-SAVE
           END-IF
           MOVE "flux_corrected_for_extinction" TO WS-NAME
           MOVE 2 TO WS-N
           MOVE 7 TO WS-A(1)
           COMPUTE WS-A(2) = 0 - WS-SAVE
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           MOVE WS-OUT(1) TO WS-A(1)
           MOVE WS-SAVE TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           IF FUNCTION ABS(WS-OUT(1) - 7) > 0.000000000007
              ADD 1 TO WS-BAD
              DISPLAY "FAIL flux round trip " WS-OUT(1)
           END-IF
      *> The line ratio returns the colour excess 0.3 (k = 1 and 2).
           MOVE "colour_excess_from_line_ratio" TO WS-NAME
           MOVE 4 TO WS-N
           COMPUTE WS-A(1) = 10 ** (0.4 * 0.3 * (2.0 - 1.0))
           MOVE 1 TO WS-A(2) WS-A(3)
           MOVE 2 TO WS-A(4)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           IF FUNCTION ABS(WS-OUT(1) - 0.3) > 0.000000000001
              ADD 1 TO WS-BAD
              DISPLAY "FAIL colour excess " WS-OUT(1)
           END-IF
      *> The stellar excess with the Calzetti ratio 0.44 of the nebular one.
           MOVE "stellar_colour_excess" TO WS-NAME
           MOVE 2 TO WS-N
           MOVE 1 TO WS-A(1)
           MOVE 0.44 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           IF FUNCTION ABS(WS-OUT(1) - 0.44) > 0.000000000000001
              ADD 1 TO WS-BAD
              DISPLAY "FAIL stellar excess " WS-OUT(1)
           END-IF
      *> The velocity conventions take the same z back: radio, optical, relativistic.
           PERFORM VARYING WS-I FROM 0 BY 1 UNTIL WS-I > 2
              MOVE "velocity_from_redshift" TO WS-NAME
              MOVE 2 TO WS-N
              MOVE WS-I TO WS-A(1)
              MOVE 0.1 TO WS-A(2)
              PERFORM CALL-IT
              PERFORM EXPECT-OK
              MOVE WS-OUT(1) TO WS-A(2)
              MOVE "redshift_from_velocity" TO WS-NAME
              PERFORM CALL-IT
              PERFORM EXPECT-OK
              IF FUNCTION ABS(WS-OUT(1) - 0.1) > 0.0000000000001
                 ADD 1 TO WS-BAD
                 DISPLAY "FAIL redshift round trip " WS-I " " WS-OUT(1)
              END-IF
           END-PERFORM
      *> A line width of 1 at wavelength 5000 is 59.9584916 km/s; the intrinsic width is sqrt(25-9).
           MOVE "line_width_km_s" TO WS-NAME
           MOVE 2 TO WS-N
           MOVE 1 TO WS-A(1)
           MOVE 5000 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           IF FUNCTION ABS(WS-OUT(1) - 59.9584916) > 0.000001
              ADD 1 TO WS-BAD
              DISPLAY "FAIL line width km/s " WS-OUT(1)
           END-IF
           MOVE "line_width_intrinsic" TO WS-NAME
           MOVE 5 TO WS-A(1)
           MOVE 3 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-OK
           IF FUNCTION ABS(WS-OUT(1) - 4) > 0.0000000000001
              ADD 1 TO WS-BAD
              DISPLAY "FAIL intrinsic width " WS-OUT(1)
           END-IF.
       INVALID-CHECKS.
      *> One invalid input for each of the 16 functions.
           MOVE "dust_extinction_ratio" TO WS-NAME
           MOVE 3 TO WS-N
           MOVE RM-CURVE-CCM89 TO WS-A(1)
           MOVE 100 TO WS-A(2)
           MOVE 3.1 TO WS-A(3)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "dust_extinction_coefficient" TO WS-NAME
           MOVE 9 TO WS-A(1)
           MOVE 0.55 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "dust_extinction_magnitude" TO WS-NAME
           MOVE 4 TO WS-N
           MOVE RM-CURVE-SMC-BAR-G03 TO WS-A(1)
           MOVE 0.5 TO WS-A(2)
           MOVE 2.74 TO WS-A(3)
           MOVE 0.3 TO WS-A(4)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "flux_corrected_for_extinction" TO WS-NAME
           MOVE 2 TO WS-N
           MOVE 1 TO WS-A(1)
           MOVE SPACES TO WS-TXT
           STRING "nan" X"00" DELIMITED BY SIZE INTO WS-TXT
           CALL "sscanf" USING WS-TXT Z"%lf" WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "colour_excess_from_line_ratio" TO WS-NAME
           MOVE 4 TO WS-N
           MOVE 2 TO WS-A(1)
           MOVE 1 TO WS-A(2) WS-A(3) WS-A(4)
           PERFORM CALL-IT
           IF FUNCTION MOD(WS-RC, 256) NOT = RM-ASTROOBS-NO-VALUE
              ADD 1 TO WS-BAD
              DISPLAY "FAIL no value expected: equal k rc=" WS-RC
           END-IF
           MOVE "stellar_colour_excess" TO WS-NAME
           MOVE 2 TO WS-N
           MOVE -1 TO WS-A(1)
           MOVE 0.44 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "air_refractivity" TO WS-NAME
           MOVE RM-AIR-CIDDOR-1996 TO WS-A(1)
           MOVE 1000 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "air_wavelength_from_vacuum" TO WS-NAME
           MOVE 7 TO WS-A(1)
           MOVE 5000 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "vacuum_wavelength_from_air" TO WS-NAME
           MOVE RM-AIR-IUGG-1999 TO WS-A(1)
           MOVE -5 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "velocity_from_redshift" TO WS-NAME
           MOVE RM-VELOCITY-RADIO TO WS-A(1)
           MOVE -1 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "redshift_from_velocity" TO WS-NAME
           MOVE RM-VELOCITY-OPTICAL TO WS-A(1)
           COMPUTE WS-A(2) = 0 - 299792.458
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "velocity_from_wavelength" TO WS-NAME
           MOVE 3 TO WS-N
           MOVE RM-VELOCITY-RADIO TO WS-A(1)
           MOVE 5000 TO WS-A(2)
           MOVE 0 TO WS-A(3)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "line_width_km_s" TO WS-NAME
           MOVE 2 TO WS-N
           MOVE -1 TO WS-A(1)
           MOVE 5000 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "line_width_intrinsic" TO WS-NAME
           MOVE 1 TO WS-A(1)
           MOVE 2 TO WS-A(2)
           PERFORM CALL-IT
           IF FUNCTION MOD(WS-RC, 256) NOT = RM-ASTROOBS-NO-VALUE
              ADD 1 TO WS-BAD
              DISPLAY "FAIL no value expected: width rc=" WS-RC
           END-IF
           MOVE "k_correction_power_law" TO WS-NAME
           MOVE -2 TO WS-A(1)
           MOVE 0 TO WS-A(2)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID
           MOVE "log10_nu_l_nu" TO WS-NAME
           MOVE 3 TO WS-N
           MOVE 1 TO WS-A(1)
           MOVE 0 TO WS-A(2)
           MOVE 1 TO WS-A(3)
           PERFORM CALL-IT
           PERFORM EXPECT-INVALID.
       END PROGRAM DUST-SPECTRUM.
