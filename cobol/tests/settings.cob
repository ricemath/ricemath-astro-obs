       identification division.
       program-id. settings-check.
       environment division.
       input-output section.
       file-control.
           select cases-file assign to cases-path
               organization line sequential file status fs.
           select answers-file assign to answers-path
               organization line sequential.
       data division.
       file section.
       fd cases-file.
       01 case-line pic x(8192).
       fd answers-file.
       01 answer-line pic x(512).
       working-storage section.
           copy RMASTRO.
           copy RMASTROS.
       01 cases-path pic x(512).
       01 answers-path pic x(512).
       01 fs pic xx.
       01 block-a usage pointer.
       01 block-b usage pointer.
       01 saved-fingerprint binary-double unsigned.
       01 expected-fingerprint binary-double unsigned.
       01 version-text based pic x(128).
       01 mode-name pic x(8).
       01 raw-text pic x(8192).
       01 field-a pic x(256).
       01 field-b pic x(256).
       01 outcome pic x(16).
       01 count-text pic x(32).
       01 hex-text pic x(16).
       01 error-name pic x(40).
       01 line-text pic x(32).
       01 start-text pic x(32).
       01 end-text pic x(32).
       01 hex-digits pic x(16) value "0123456789abcdef".
       01 i binary-long.
       01 j binary-long.
       01 k binary-long.
       01 digit binary-long.
       01 rows-seen binary-long value 0.
       01 row-length binary-long.
       01 label-text pic x(80).
       procedure division.
           accept cases-path from argument-value
           accept answers-path from argument-value
           call static "rm_astroobs_version" returning RMS-VERSION
           if RMS-VERSION = null
               move "version pointer" to label-text perform fail
           end-if
           set address of version-text to RMS-VERSION
           if version-text(1:1) = x"00"
               move "version text" to label-text perform fail
           end-if
           call static "rm_astroobs_settings_size" returning RMS-SIZE
           call static "rm_astroobs_settings_align" returning RMS-ALIGN
           if RMS-SIZE = 0 or RMS-ALIGN = 0
               move "block layout" to label-text perform fail
           end-if
           allocate RMS-SIZE characters returning block-a
           allocate RMS-SIZE characters returning block-b
           set RMS-BLOCK to block-a
           perform defaults
           call static "rm_astroobs_settings_key_count"
               returning RMS-KEY-COUNT
           if RMS-KEY-COUNT = 0
               move "key count" to label-text perform fail
           end-if
           perform varying RMS-INDEX from 0 by 1
               until RMS-INDEX >= RMS-KEY-COUNT
               call static "rm_astroobs_settings_info" using
                   by value RMS-INDEX by reference RMS-INFO
                   RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
               perform check-ok
               if RMS-KIND = 0
                   call static "rm_astroobs_settings_get" using
                       by value RMS-BLOCK by reference RMS-KEY
                       RMS-VALUE RM-ASTROOBS-ERROR-DETAIL
                       returning RMS-RC
                   perform check-ok
                   if RMS-VALUE not = RMS-DEFAULT-VALUE
                       move "numeric default" to label-text perform fail
                   end-if
               else
                   call static "rm_astroobs_settings_get_named" using
                       by value RMS-BLOCK by reference RMS-KEY
                       RMS-BUFFER by value RMS-CAPACITY
                       by reference RMS-LENGTH RM-ASTROOBS-ERROR-DETAIL
                       returning RMS-RC
                   perform check-ok
                   if RMS-BUFFER(1:RMS-LENGTH) not =
                       RMS-DEFAULT-NAME(1:RMS-LENGTH)
                       move "named default" to label-text perform fail
                   end-if
               end-if
           end-perform
           call static "rm_astroobs_settings_info" using
               by value RMS-KEY-COUNT by reference RMS-INFO
               RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           if RMS-RC = 0
               move "info past end" to label-text perform fail
           end-if
           move z"velocity_convention" to RMS-INPUT-KEY
           move 1 to RMS-CAPACITY
           move 99 to RMS-LENGTH
           call static "rm_astroobs_settings_get_named" using
               by value RMS-BLOCK by reference RMS-INPUT-KEY RMS-BUFFER
               by value RMS-CAPACITY by reference RMS-LENGTH
               RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           if RMS-RC = 0 or RMS-LENGTH not = 99
               or RM-DETAIL-EXPECTED <= RMS-CAPACITY
               move "small named buffer" to label-text perform fail
           end-if
           call static "rm_astroobs_settings_write_yaml" using
               by value RMS-BLOCK by reference RMS-BUFFER
               by value RMS-CAPACITY by reference RMS-LENGTH
               RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           if RMS-RC = 0 or RMS-LENGTH not = 99
               or RM-DETAIL-EXPECTED <= RMS-CAPACITY
               move "small YAML buffer" to label-text perform fail
           end-if
           move length of RMS-BUFFER to RMS-CAPACITY
           move z"no_such_key" to RMS-INPUT-KEY
           move 99 to RMS-VALUE
           call static "rm_astroobs_settings_get" using
               by value RMS-BLOCK by reference RMS-INPUT-KEY RMS-VALUE
               RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           if RMS-RC = 0 or RMS-VALUE not = 99
               move "invalid get preserves output" to label-text
               perform fail
           end-if
           open input cases-file answers-file
           read answers-file
           unstring answer-line delimited by x"09" into
               outcome hex-text end-unstring
           perform parse-fingerprint
           perform fingerprint
           if RMS-FINGERPRINT not = expected-fingerprint
               move "default fingerprint" to label-text perform fail
           end-if
           perform until fs = "10"
               read cases-file
               evaluate fs
                 when "00"
                   if case-line not = spaces and case-line(1:1) not = "#"
                       perform replay-case
                   end-if
                 when "10" continue
                 when other
                   move "case input" to label-text perform fail
               end-evaluate
           end-perform
           close cases-file answers-file
           if rows-seen = 0
               move "empty replay" to label-text perform fail
           end-if
           free block-a block-b
           display "SETTINGS OK " rows-seen " cases; metadata and ABI"
           move 0 to return-code
           goback.
       defaults.
           call static "rm_astroobs_settings_default" using
               by value RMS-BLOCK by reference RM-ASTROOBS-ERROR-DETAIL
               returning RMS-RC
           perform check-ok.
       fingerprint.
           call static "rm_astroobs_settings_fingerprint" using
               by value RMS-BLOCK by reference RMS-FINGERPRINT
               RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           perform check-ok.
       replay-case.
           add 1 to rows-seen
           perform defaults
           perform fingerprint
           move RMS-FINGERPRINT to saved-fingerprint
           move spaces to mode-name raw-text
           unstring case-line delimited by x"09" into mode-name
               end-unstring
           compute i = function length(function trim(mode-name)) + 2
           move case-line(i:) to raw-text
           move low-values to RMS-TEXT
           move 1 to j
           compute row-length = function length(
               function trim(raw-text trailing))
           perform varying i from 1 by 1 until i > row-length
               if raw-text(i:1) = x"5c" and i < row-length
                   add 1 to i
                   evaluate raw-text(i:1)
                     when "n" move x"0a" to RMS-TEXT(j:1)
                     when "t" move x"09" to RMS-TEXT(j:1)
                     when "r" move x"0d" to RMS-TEXT(j:1)
                     when other move raw-text(i:1) to RMS-TEXT(j:1)
                   end-evaluate
               else
                   move raw-text(i:1) to RMS-TEXT(j:1)
               end-if
               add 1 to j
           end-perform
           evaluate mode-name
             when "yaml"
               call static "rm_astroobs_settings_apply_yaml" using
                   by value RMS-BLOCK by reference RMS-TEXT RMS-COUNT
                   RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
             when "env"
               call static "rm_astroobs_settings_apply_env_text" using
                   by value RMS-BLOCK by reference RMS-TEXT RMS-COUNT
                   RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
             when other
               move spaces to field-a field-b
               unstring raw-text delimited by x"09" into
                   field-a field-b end-unstring
               move low-values to RMS-INPUT-KEY RMS-NAME
               string function trim(field-a) into RMS-INPUT-KEY
               end-string
               string function trim(field-b) into RMS-NAME end-string
               move 1 to RMS-COUNT
               if mode-name = "set"
                   move low-values to RMS-TEXT
                   string function trim(field-b) into RMS-TEXT
                   end-string
                   call "sscanf" using RMS-TEXT z"%lf" RMS-VALUE
                   call static "rm_astroobs_settings_set" using
                       by value RMS-BLOCK by reference RMS-INPUT-KEY
                       by value RMS-VALUE
                       by reference RM-ASTROOBS-ERROR-DETAIL
                       returning RMS-RC
               else
                   call static "rm_astroobs_settings_set_named" using
                       by value RMS-BLOCK by reference RMS-INPUT-KEY
                       RMS-NAME RM-ASTROOBS-ERROR-DETAIL
                       returning RMS-RC
               end-if
           end-evaluate
           read answers-file
           move spaces to outcome count-text hex-text error-name
               line-text start-text end-text
           if RMS-RC = 0
               unstring answer-line delimited by x"09" into
                   outcome count-text hex-text end-unstring
               if outcome not = "ok" or RMS-COUNT not =
                   function numval(count-text)
                   move "replay success/count" to label-text perform fail
               end-if
               perform parse-fingerprint
               perform fingerprint
               if RMS-FINGERPRINT not = expected-fingerprint
                   move "replay fingerprint" to label-text perform fail
               end-if
           else
               unstring answer-line delimited by x"09" into outcome
                   error-name line-text start-text end-text end-unstring
               if outcome not = "err"
                   move "unexpected error" to label-text perform fail
               end-if
               if mode-name = "yaml" or mode-name = "env"
                   if RM-DETAIL-INDEX not = function numval(line-text)
                       or RM-DETAIL-EXPECTED not =
                           function numval(start-text)
                       or RM-DETAIL-FOUND not = function numval(end-text)
                       move "error positions" to label-text perform fail
                   end-if
               end-if
               perform fingerprint
               if RMS-FINGERPRINT not = saved-fingerprint
                   move "failed call changed block" to label-text
                   perform fail
               end-if
           end-if
           call static "rm_astroobs_settings_validate" using
               by value RMS-BLOCK by reference RM-ASTROOBS-ERROR-DETAIL
               returning RMS-RC
           perform check-ok
           call static "rm_astroobs_settings_write_yaml" using
               by value RMS-BLOCK by reference RMS-BUFFER
               by value RMS-CAPACITY by reference RMS-LENGTH
               RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           perform check-ok
           move RMS-BUFFER to RMS-TEXT
           set RMS-BLOCK to block-b
           perform defaults
           call static "rm_astroobs_settings_apply_yaml" using
               by value RMS-BLOCK by reference RMS-TEXT RMS-COUNT
               RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           perform check-ok
           move RMS-FINGERPRINT to saved-fingerprint
           perform fingerprint
           if RMS-FINGERPRINT not = saved-fingerprint
               move "YAML round trip" to label-text perform fail
           end-if
           move z"UNRELATED_VARIABLE" to RMS-INPUT-KEY
           move z"1" to RMS-NAME
           call static "rm_astroobs_settings_apply_env_var" using
               by value RMS-BLOCK by reference RMS-INPUT-KEY RMS-NAME
               RMS-APPLIED RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           perform check-ok
           if RMS-APPLIED not = 0
               move "unrelated variable" to label-text perform fail
           end-if
           move z"RICEMATH_ASTROOBS_VELOCITY_CONVENTION"
               to RMS-INPUT-KEY
           move z"radio" to RMS-NAME
           call static "rm_astroobs_settings_apply_env_var" using
               by value RMS-BLOCK by reference RMS-INPUT-KEY RMS-NAME
               RMS-APPLIED RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           perform check-ok
           if RMS-APPLIED not = 1
               move "applied variable" to label-text perform fail
           end-if
           move z"velocity_convention" to RMS-INPUT-KEY
           call static "rm_astroobs_settings_get_named" using
               by value RMS-BLOCK by reference RMS-INPUT-KEY RMS-BUFFER
               by value RMS-CAPACITY by reference RMS-LENGTH
               RM-ASTROOBS-ERROR-DETAIL returning RMS-RC
           perform check-ok
           if RMS-LENGTH not = 5 or RMS-BUFFER(1:5) not = "radio"
               move "variable named result" to label-text perform fail
           end-if
           set RMS-BLOCK to block-a.
       parse-fingerprint.
           move 0 to expected-fingerprint
           perform varying k from 1 by 1 until k > 16
               move 0 to digit
               inspect hex-digits tallying digit for characters
                   before initial hex-text(k:1)
               if digit > 15
                   move "oracle hex" to label-text perform fail
               end-if
               compute expected-fingerprint =
                   expected-fingerprint * 16 + digit
           end-perform.
       check-ok.
           if RMS-RC not = 0
               move "C status" to label-text perform fail
           end-if.
       fail.
           display "SETTINGS FAIL " function trim(label-text)
               " case " rows-seen " status " RMS-RC
           move 1 to return-code
           stop run.
