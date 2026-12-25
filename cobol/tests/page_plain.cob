      *> Page example: a plain call of plate_scale (focal length 1000.0) through RMCALL64.
      *> Build: see docs/cobol.md.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAGE-PLAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY RMASTRO.
       01 WS-NAME PIC X(40) VALUE "plate_scale".
       01 WS-N BINARY-LONG VALUE 1.
       01 WS-ARGS.
          05 WS-A COMP-2 OCCURS 64.
       01 WS-OUTS.
          05 WS-OUT COMP-2 OCCURS 2.
       01 WS-RC BINARY-LONG.
       PROCEDURE DIVISION.
           MOVE 1000.0 TO WS-A(1)
           CALL STATIC "RMCALL64" USING WS-NAME WS-N WS-ARGS WS-OUTS
              RM-ASTROOBS-ERROR-DETAIL WS-RC
           DISPLAY "status " WS-RC " value " WS-OUT(1)
           STOP RUN.
