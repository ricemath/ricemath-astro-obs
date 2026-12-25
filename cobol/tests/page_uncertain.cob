      *> Page example: the same call of plate_scale with an uncertainty (focal length 1000.0,
      *> standard deviation 2.0) through RMUNC64.
      *> Build: see docs/cobol.md.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAGE-UNCERTAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY RMASTRO.
           COPY RMASTROU.
       PROCEDURE DIVISION.
           MOVE "plate_scale" TO RMU-NAME
           MOVE 1000.0 TO RMU-V(1)
           MOVE 2.0 TO RMU-U(1)
           MOVE 0 TO RMU-HAS-CORR
           CALL STATIC "RMUNC64" USING RMU-NAME RMU-PAIRS RMU-CORR
              RMU-HAS-CORR RMU-VALUE RMU-STD-DEV RMU-NOTE RMU-GRAD
              RMU-NOTE-TEXT RM-ASTROOBS-ERROR-DETAIL RMU-RC
           DISPLAY "status " RMU-RC " value " RMU-VALUE
              " std_dev " RMU-STD-DEV
           DISPLAY "gradient " RMU-G(1)
           STOP RUN.
