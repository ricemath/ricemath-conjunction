      *> Closest approach of two objects, and what an error looks like.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMERROR.
       COPY RMSTATE REPLACING LEADING ==RM-STATE== BY ==S1==.
       COPY RMSTATE REPLACING LEADING ==RM-STATE== BY ==S2==.
       COPY RMAPPR REPLACING LEADING ==RM-APPROACH== BY ==OUT==.
       01 RC USAGE BINARY-LONG.
       01 LO USAGE COMP-2 VALUE 2.0.
       01 HI USAGE COMP-2 VALUE 1.0.
       01 PROB USAGE COMP-2.
       01 SHOWN PIC -9.99.
       01 NAME-PTR USAGE POINTER.
       01 NAME-TEXT PIC X(40) BASED.
       01 NAME-SHOWN PIC X(40).
       PROCEDURE DIVISION.
           MOVE 0 TO S1-R (1) S1-R (2)
               S1-R (3) S1-V (2)
               S1-V (3)
           MOVE 1 TO S1-V (1)
           MOVE 10 TO S2-R (1)
           MOVE 3 TO S2-R (2)
           MOVE 0 TO S2-R (3) S2-V (2)
               S2-V (3)
           MOVE -1 TO S2-V (1)
           CALL "rm_conjunction_closest_approach" USING
               BY REFERENCE S1 S2 OUT RM-ERROR-DETAIL RETURNING RC
           IF RC NOT = RM-CONJUNCTION-OK
               DISPLAY "closest_approach failed"
               STOP RUN
           END-IF
           MOVE OUT-T TO SHOWN
           DISPLAY "time  = " SHOWN
           MOVE OUT-MISS TO SHOWN
           DISPLAY "miss  = " SHOWN
           MOVE OUT-SPEED TO SHOWN
           DISPLAY "speed = " SHOWN
           CALL "rm_conjunction_normal_interval" USING
               BY VALUE LO HI
               BY REFERENCE PROB RM-ERROR-DETAIL RETURNING RC
           IF RC NOT = RM-CONJUNCTION-OK
               INSPECT RM-ERROR-FIELD REPLACING ALL X"00" BY SPACE
               INSPECT RM-ERROR-REASON REPLACING ALL X"00" BY SPACE
               CALL "rm_conjunction_error_kind_name" USING
                   BY VALUE RC RETURNING NAME-PTR
               SET ADDRESS OF NAME-TEXT TO NAME-PTR
               MOVE NAME-TEXT TO NAME-SHOWN
               INSPECT NAME-SHOWN REPLACING ALL X"00" BY SPACE
               DISPLAY "status " RC
               DISPLAY "kind   " FUNCTION TRIM(NAME-SHOWN)
               DISPLAY "field  " FUNCTION TRIM(RM-ERROR-FIELD)
               DISPLAY "reason " FUNCTION TRIM(RM-ERROR-REASON)
           END-IF
           STOP RUN.
