      *> Given two positions with covariances and a bad tail input, when the
      *> distance functions are called from COBOL, then the results are right
      *> and the caller gets invalid_input for the bad input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DISTANCE3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMERROR.
       COPY RMVEC3 REPLACING LEADING ==RM-VEC3== BY ==R1==.
       COPY RMVEC3 REPLACING LEADING ==RM-VEC3== BY ==R2==.
       COPY RMCOV3 REPLACING LEADING ==RM-COV3== BY ==C1==.
       COPY RMCOV3 REPLACING LEADING ==RM-COV3== BY ==C2==.
       01 RC USAGE BINARY-LONG.
       01 KIND USAGE BINARY-LONG.
       01 OUT USAGE COMP-2.
       01 D USAGE COMP-2.
       01 DIFF USAGE COMP-2.
       01 FAILED PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           MOVE 0 TO R1-X R1-Y R1-Z
           MOVE 3 TO R2-X
           MOVE 4 TO R2-Y
           MOVE 0 TO R2-Z
           MOVE 1 TO C1-XX C1-YY C1-ZZ
           MOVE 0 TO C1-XY C1-XZ C1-YZ
           MOVE 0 TO C2-XX C2-XY C2-XZ C2-YY C2-YZ C2-ZZ
           CALL "rm_conjunction_mahalanobis_3d" USING
               BY REFERENCE R1 R2 C1 C2 OUT RM-ERROR-DETAIL
               RETURNING RC
           DISPLAY "mahalanobis_3d: status " RC " value " OUT
           COMPUTE DIFF = OUT - 5
           IF RC NOT = 0 OR DIFF > 0.000000000001 OR DIFF < -0.000000000001
               MOVE 1 TO FAILED
           END-IF
           MOVE 2 TO D
           CALL "rm_conjunction_mahalanobis_3d_tail" USING
               BY VALUE D BY REFERENCE OUT RM-ERROR-DETAIL
               RETURNING RC
           DISPLAY "mahalanobis_3d_tail: status " RC " value " OUT
           COMPUTE DIFF = OUT - 0.261464129949111
           IF RC NOT = 0 OR DIFF > 0.00000000000001 OR DIFF < -0.00000000000001
               MOVE 1 TO FAILED
           END-IF
           MOVE -1 TO D
           CALL "rm_conjunction_mahalanobis_3d_tail" USING
               BY VALUE D BY REFERENCE OUT RM-ERROR-DETAIL
               RETURNING RC
           CALL "rm_conjunction_error_kind" USING
               BY VALUE RC RETURNING KIND
           DISPLAY "negative d: status " RC " kind " KIND
           IF KIND NOT = RM-CONJUNCTION-INVALID-INPUT
               MOVE 1 TO FAILED
           END-IF
           IF FAILED = 1
               DISPLAY "distance3: FAILED"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "distance3: ok"
           END-IF
           STOP RUN.
