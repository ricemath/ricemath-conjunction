      *> Plain call and uncertain (-U) call side by side, then the note field
      *> and the note text. The plain call does not change.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMERROR.
       COPY RMUNC.
       COPY RMUNCREC REPLACING LEADING ==RM-UNC== BY ==U==.
       01 RC USAGE BINARY-LONG.
       01 LO USAGE COMP-2 VALUE -1.
       01 HI USAGE COMP-2 VALUE 2.
       01 PROB USAGE COMP-2.
       01 SHOWN PIC -9.999999.
       01 NOTE-PTR USAGE POINTER.
       01 NOTE-VIEW PIC X(60) BASED.
       01 NOTE-TEXT PIC X(60).
       01 NULLP USAGE POINTER VALUE NULL.
       01 KIND USAGE BINARY-LONG.
       PROCEDURE DIVISION.
      *> Plain call: the probability of a standard normal in [-1, 2].
           CALL "rm_conjunction_normal_interval" USING
               BY VALUE LO HI
               BY REFERENCE PROB RM-ERROR-DETAIL RETURNING RC
           IF RC NOT = RM-CONJUNCTION-OK
               DISPLAY "normal_interval failed"
               STOP RUN
           END-IF
           MOVE PROB TO SHOWN
           DISPLAY "plain     = " SHOWN
      *> Uncertain call: the same inputs with a standard deviation each.
           MOVE -1.0 TO U-VAL (1)
           MOVE 2.0 TO U-VAL (2)
           MOVE 0.001 TO U-STD (1)
           MOVE 0.002 TO U-STD (2)
           CALL RM-NORMAL-INTERVAL-U USING
               BY REFERENCE U-VAL (1) U-STD (1)
               BY VALUE NULLP
               BY REFERENCE U-OVAL (1) U-OSTD (1) U-GRAD (1) U-NOTE (1)
                   RM-ERROR-DETAIL
               RETURNING RC
           IF RC NOT = RM-CONJUNCTION-OK
               DISPLAY "uncertain call failed"
               STOP RUN
           END-IF
           MOVE U-OVAL (1) TO SHOWN
           DISPLAY "value     = " SHOWN
           MOVE U-OSTD (1) TO SHOWN
           DISPLAY "std_dev   = " SHOWN
           MOVE U-GRAD (1) TO SHOWN
           DISPLAY "d/d lo    = " SHOWN
           MOVE U-GRAD (2) TO SHOWN
           DISPLAY "d/d hi    = " SHOWN
           DISPLAY "note      = " U-NOTE (1)
      *> Near a limit: p = 0.001 with std_dev 0.0008 leaves (0, 1).
           MOVE 0.001 TO U-VAL (1)
           MOVE 0.0008 TO U-STD (1)
           CALL RM-NORMAL-QUANTILE-U USING
               BY REFERENCE U-VAL (1) U-STD (1)
               BY VALUE NULLP
               BY REFERENCE U-OVAL (1) U-OSTD (1) U-GRAD (1) U-NOTE (1)
                   RM-ERROR-DETAIL
               RETURNING RC
           IF RC NOT = RM-CONJUNCTION-OK
               DISPLAY "quantile call failed"
               STOP RUN
           END-IF
           MOVE U-OVAL (1) TO SHOWN
           DISPLAY "quantile  = " SHOWN
           COMPUTE KIND = FUNCTION MOD (U-NOTE (1), 256)
           IF KIND = RM-CONJUNCTION-NOTE-NEAR-LIMIT
               CALL "rm_conjunction_note_text" USING
                   BY VALUE U-NOTE (1) RETURNING NOTE-PTR
               SET ADDRESS OF NOTE-VIEW TO NOTE-PTR
               UNSTRING NOTE-VIEW DELIMITED BY X"00" INTO NOTE-TEXT
               DISPLAY "note text = " FUNCTION TRIM (NOTE-TEXT)
           ELSE
               DISPLAY "note text = none"
           END-IF
      *> A negative standard deviation is an error that names std_dev.
           MOVE -0.5 TO U-STD (1)
           CALL RM-NORMAL-QUANTILE-U USING
               BY REFERENCE U-VAL (1) U-STD (1)
               BY VALUE NULLP
               BY REFERENCE U-OVAL (1) U-OSTD (1) U-GRAD (1) U-NOTE (1)
                   RM-ERROR-DETAIL
               RETURNING RC
           IF RC = RM-CONJUNCTION-OK
               DISPLAY "negative std_dev was accepted"
               STOP RUN
           END-IF
           DISPLAY "error     = " FUNCTION TRIM (RM-ERROR-FIELD)
           STOP RUN.
