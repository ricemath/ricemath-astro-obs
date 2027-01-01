      *> Direct settings calls on the 64-bit C ABI (size_t is 8 bytes).
      *> COPY RMASTRO as well for RM-ASTROOBS-ERROR-DETAIL.
      *> Allocate RMS-SIZE bytes with ALLOCATE, retaining RMS-ALIGN alignment.
      *> Pass RMS-BLOCK BY VALUE; pass records and text BY REFERENCE.
      *> Text inputs end in X"00"; capacity includes room for that byte.
       01 RMS-BLOCK usage pointer.
       01 RMS-VERSION usage pointer.
       01 RMS-SIZE binary-double unsigned.
       01 RMS-ALIGN binary-double unsigned.
       01 RMS-KEY-COUNT binary-double unsigned.
       01 RMS-INDEX binary-double unsigned.
       01 RMS-CAPACITY binary-double unsigned value 8192.
       01 RMS-LENGTH binary-double unsigned.
       01 RMS-COUNT binary-double unsigned.
       01 RMS-FINGERPRINT binary-double unsigned.
       01 RMS-APPLIED binary-long.
       01 RMS-RC binary-long.
       01 RMS-VALUE comp-2.
       01 RMS-INPUT-KEY pic x(128).
       01 RMS-NAME pic x(128).
       01 RMS-TEXT pic x(8192).
       01 RMS-BUFFER pic x(8192).
      *> rm_astroobs_key_info: explicit C padding before the first double.
       01 RMS-INFO.
          05 RMS-KIND binary-long unsigned.
          05 filler pic x(4).
          05 RMS-DEFAULT-VALUE comp-2.
          05 RMS-MIN comp-2.
          05 RMS-MAX comp-2.
          05 RMS-KEY pic x(32).
          05 RMS-DEFAULT-NAME pic x(32).
          05 RMS-UNIT pic x(128).
          05 RMS-CITATION pic x(128).
          05 RMS-LOCATOR pic x(128).
          05 RMS-DESCRIPTION pic x(128).
