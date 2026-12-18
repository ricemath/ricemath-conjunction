      *> Given the helper functions of the C header and input that the C
      *> library rejects, when they are called from COBOL, then the caller
      *> gets a status or a text and the process does not stop.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SMOKE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMERROR.
       COPY RMSTATE REPLACING LEADING ==RM-STATE== BY ==S1==.
       COPY RMSTATE REPLACING LEADING ==RM-STATE== BY ==S2==.
       COPY RMAPPR REPLACING LEADING ==RM-APPROACH== BY ==OUT==.
       01 RC USAGE BINARY-LONG.
       01 KIND USAGE BINARY-LONG.
       01 NAME-PTR USAGE POINTER.
       01 TEXT-VIEW PIC X(40) BASED.
       01 SHOWN PIC X(40).
       01 NAN-BYTES.
          05 NAN-VALUE USAGE COMP-2.
       01 NAN-RAW REDEFINES NAN-BYTES PIC X(8).
       01 BAD USAGE COMP-2.
       01 PROB USAGE COMP-2.
       01 ZERO-D USAGE COMP-2 VALUE 0.
       01 FAILED PIC 9 VALUE 0.
       01 NULLP USAGE POINTER VALUE NULL.
       PROCEDURE DIVISION.
           CALL "rm_conjunction_version" RETURNING NAME-PTR
           IF NAME-PTR = NULL
               DISPLAY "version gave no text"
               MOVE 1 TO FAILED
           ELSE
               SET ADDRESS OF TEXT-VIEW TO NAME-PTR
               UNSTRING TEXT-VIEW DELIMITED BY X"00" INTO SHOWN
               DISPLAY "version " FUNCTION TRIM(SHOWN)
               IF SHOWN = SPACES
                   MOVE 1 TO FAILED
               END-IF
           END-IF
           CALL "rm_conjunction_error_kind" USING
               BY VALUE 769 RETURNING KIND
           IF KIND NOT = RM-CONJUNCTION-INVALID-INPUT
               DISPLAY "error_kind gave " KIND
               MOVE 1 TO FAILED
           END-IF
           CALL "rm_conjunction_error_kind_name" USING
               BY VALUE 2 RETURNING NAME-PTR
           SET ADDRESS OF TEXT-VIEW TO NAME-PTR
           MOVE SPACES TO SHOWN
           UNSTRING TEXT-VIEW DELIMITED BY X"00" INTO SHOWN
           DISPLAY "kind 2 is " FUNCTION TRIM(SHOWN)
           IF SHOWN NOT = "no_value"
               MOVE 1 TO FAILED
           END-IF
      *> Not a number (all bits set in the exponent) must be refused.
           MOVE X"000000000000F87F" TO NAN-RAW
           MOVE NAN-VALUE TO BAD
           CALL "rm_conjunction_normal_quantile" USING
               BY VALUE BAD BY REFERENCE PROB RM-ERROR-DETAIL
               RETURNING RC
           DISPLAY "not a number: status " RC
           IF RC = RM-CONJUNCTION-OK
               MOVE 1 TO FAILED
           END-IF
      *> A null pointer for the detail is allowed; a null result is not.
           CALL "rm_conjunction_normal_quantile" USING
               BY VALUE ZERO-D BY REFERENCE PROB BY VALUE NULLP
               RETURNING RC
           DISPLAY "p = 0, no detail: status " RC
           IF RC = RM-CONJUNCTION-OK
               MOVE 1 TO FAILED
           END-IF
           CALL "rm_conjunction_closest_approach" USING
               BY VALUE NULLP NULLP NULLP NULLP RETURNING RC
           DISPLAY "null pointers: status " RC
           IF FUNCTION MOD(RC, 256) NOT = RM-CONJUNCTION-NULL-POINTER
               MOVE 1 TO FAILED
           END-IF
           IF FAILED = 1
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "smoke: ok"
           END-IF
           STOP RUN.
