      *> Example: a -U call and its note. A focal length of 1.0 with a deviation of 0.8 has an
      *> interval that leaves the range of the input, so the call succeeds and the note names it.
      *> Build: see cobol/build.sh. Expected last line: NOTE EXAMPLE OK
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOTE-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY RMASTRO.
           COPY RMASTROU.
       PROCEDURE DIVISION.
           MOVE "plate_scale" TO RMU-NAME
           MOVE 1.0 TO RMU-V(1)
           MOVE 0.8 TO RMU-U(1)
           MOVE 0 TO RMU-HAS-CORR
           CALL STATIC "RMUNC64" USING RMU-NAME RMU-PAIRS RMU-CORR
              RMU-HAS-CORR RMU-VALUE RMU-STD-DEV RMU-NOTE RMU-GRAD
              RMU-NOTE-TEXT RM-ASTROOBS-ERROR-DETAIL RMU-RC
           DISPLAY "status " RMU-RC " value " RMU-VALUE
              " std_dev " RMU-STD-DEV
           DISPLAY "gradient " RMU-G(1)
           DISPLAY "note " FUNCTION TRIM(RMU-NOTE-TEXT)
           IF RMU-RC = RM-ASTROOBS-OK
              AND FUNCTION MOD(RMU-NOTE, 256) = RMU-NOTE-NEAR-LIMIT
              AND RMU-NOTE-TEXT = "near_limit: focal_length"
              DISPLAY "NOTE EXAMPLE OK"
           ELSE
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
