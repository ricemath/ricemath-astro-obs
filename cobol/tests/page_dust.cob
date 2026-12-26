      *> Example: the wavelength in air of 5000 angstrom of vacuum (Ciddor 1996), and the dust ratio
      *> of the CCM89 curve at 0.55 micrometre with R_V 3.1. Expected last line: PAGE DUST OK
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAGE-DUST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           COPY RMASTRO.
       01 WS-NAME PIC X(40).
       01 WS-N BINARY-LONG.
       01 WS-ARGS.
          05 WS-A COMP-2 OCCURS 64.
       01 WS-OUTS.
          05 WS-OUT COMP-2 OCCURS 2.
       01 WS-RC BINARY-LONG.
       01 WS-AIR COMP-2.
       PROCEDURE DIVISION.
           MOVE "air_wavelength_from_vacuum" TO WS-NAME
           MOVE 2 TO WS-N
           MOVE RM-AIR-CIDDOR-1996 TO WS-A(1)
           MOVE 5000 TO WS-A(2)
           CALL STATIC "RMCALL64" USING WS-NAME WS-N WS-ARGS WS-OUTS
              RM-ASTROOBS-ERROR-DETAIL WS-RC
           MOVE WS-OUT(1) TO WS-AIR
           DISPLAY "air wavelength " WS-AIR " status " WS-RC
           MOVE "dust_extinction_ratio" TO WS-NAME
           MOVE 3 TO WS-N
           MOVE RM-CURVE-CCM89 TO WS-A(1)
           MOVE 0.55 TO WS-A(2)
           MOVE 3.1 TO WS-A(3)
           CALL STATIC "RMCALL64" USING WS-NAME WS-N WS-ARGS WS-OUTS
              RM-ASTROOBS-ERROR-DETAIL WS-RC
           DISPLAY "dust ratio " WS-OUT(1) " status " WS-RC
           IF WS-RC = RM-ASTROOBS-OK AND WS-AIR > 4998 AND WS-AIR < 4999
              AND WS-OUT(1) > 0.99 AND WS-OUT(1) < 1.01
              DISPLAY "PAGE DUST OK"
           ELSE
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
