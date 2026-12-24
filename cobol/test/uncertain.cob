      *> Given records of function name, correlation flag, values and standard
      *> deviations (binary file named by RM_UNC_IN), when each record is run
      *> through its -U entry of the copybook, then the status, the error field,
      *> the values, the gradients, the notes and the note texts are written to
      *> the binary file named by RM_UNC_OUT. A test program compares them.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCTEST.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT INFILE ASSIGN TO DYNAMIC IN-PATH
               ORGANIZATION SEQUENTIAL.
           SELECT OUTFILE ASSIGN TO DYNAMIC OUT-PATH
               ORGANIZATION SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD INFILE.
       01 IN-REC.
          05 IN-NAME PIC X(40).
          05 IN-LINKED USAGE BINARY-LONG.
          05 IN-VAL USAGE COMP-2 OCCURS 7.
          05 IN-STD USAGE COMP-2 OCCURS 7.
       FD OUTFILE.
       01 OUT-REC.
          05 OUT-STATUS USAGE BINARY-LONG.
          05 OUT-FIELD PIC X(32).
          05 OUT-OVAL USAGE COMP-2 OCCURS 3.
          05 OUT-OSTD USAGE COMP-2 OCCURS 3.
          05 OUT-GRAD USAGE COMP-2 OCCURS 21.
          05 OUT-NOTE USAGE BINARY-LONG OCCURS 3.
          05 OUT-TEXT PIC X(40) OCCURS 3.
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMERROR.
       COPY RMUNC.
       COPY RMUNCTAB.
       COPY RMUNCREC REPLACING LEADING ==RM-UNC== BY ==U==.
       01 IN-PATH PIC X(256).
       01 OUT-PATH PIC X(256).
       01 DONE PIC 9 VALUE 0.
       01 N USAGE BINARY-LONG.
       01 M USAGE BINARY-LONG.
       01 I USAGE BINARY-LONG.
       01 J USAGE BINARY-LONG.
       01 CORP USAGE POINTER.
       01 NOTE-PTR USAGE POINTER.
       01 NOTE-VIEW PIC X(40) BASED.
       PROCEDURE DIVISION.
           ACCEPT IN-PATH FROM ENVIRONMENT "RM_UNC_IN"
           ACCEPT OUT-PATH FROM ENVIRONMENT "RM_UNC_OUT"
           OPEN INPUT INFILE
           OPEN OUTPUT OUTFILE
           PERFORM UNTIL DONE = 1
               READ INFILE
                   AT END MOVE 1 TO DONE
                   NOT AT END PERFORM RUN-RECORD
               END-READ
           END-PERFORM
           CLOSE INFILE OUTFILE
           STOP RUN.
       RUN-RECORD.
           SET RM-U-IX TO 1
           SEARCH RM-U-ENTRY
               AT END
                   DISPLAY "unknown function " IN-NAME
                   STOP RUN
               WHEN RM-U-NAME (RM-U-IX) = IN-NAME
                   MOVE RM-U-IN (RM-U-IX) TO N
                   MOVE RM-U-OUT (RM-U-IX) TO M
           END-SEARCH
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > N
               MOVE IN-VAL (I) TO U-VAL (I)
               MOVE IN-STD (I) TO U-STD (I)
           END-PERFORM
           SET CORP TO NULL
           IF IN-LINKED NOT = 0
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > N * N
                   MOVE 1 TO U-COR (I)
               END-PERFORM
               SET CORP TO ADDRESS OF U-COR (1)
           END-IF
           INITIALIZE OUT-REC
           MOVE SPACES TO RM-ERROR-FIELD
           COPY RMUNCSEL.
           MOVE RM-ERROR-FIELD TO OUT-FIELD
           IF OUT-STATUS = RM-CONJUNCTION-OK
               PERFORM VARYING J FROM 1 BY 1 UNTIL J > M
                   MOVE U-OVAL (J) TO OUT-OVAL (J)
                   MOVE U-OSTD (J) TO OUT-OSTD (J)
                   MOVE U-NOTE (J) TO OUT-NOTE (J)
                   CALL "rm_conjunction_note_text" USING
                       BY VALUE U-NOTE (J) RETURNING NOTE-PTR
                   SET ADDRESS OF NOTE-VIEW TO NOTE-PTR
                   UNSTRING NOTE-VIEW DELIMITED BY X"00"
                       INTO OUT-TEXT (J)
               END-PERFORM
               PERFORM VARYING J FROM 1 BY 1 UNTIL J > M * N
                   MOVE U-GRAD (J) TO OUT-GRAD (J)
               END-PERFORM
           END-IF
           WRITE OUT-REC.
