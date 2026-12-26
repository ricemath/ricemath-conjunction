      *> Given the results of the C library for every f32 fixture case (one
      *> line per case), when each case is called from COBOL, then the status,
      *> the field and every result bit agree.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY32.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RESULTS ASSIGN TO DYNAMIC RES-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD RESULTS.
       01 LINE-TEXT PIC X(24000).
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMERROR.
       COPY RMSTATEF REPLACING LEADING ==RM-STATE-F32== BY ==S1==.
       COPY RMSTATEF REPLACING LEADING ==RM-STATE-F32== BY ==S2==.
       COPY RMSTATEF REPLACING LEADING ==RM-STATE-F32== BY ==OS==.
       COPY RMCOV3F REPLACING LEADING ==RM-COV3-F32== BY ==C1==.
       COPY RMCOV3F REPLACING LEADING ==RM-COV3-F32== BY ==C2==.
       COPY RMCOV3F REPLACING LEADING ==RM-COV3-F32== BY ==OC==.
       COPY RMENCF REPLACING LEADING ==RM-ENCOUNTER-F32== BY ==EN==.
       COPY RMENCF REPLACING LEADING ==RM-ENCOUNTER-F32== BY ==OE==.
       COPY RMAPPRF REPLACING LEADING ==RM-APPROACH-F32== BY ==OA==.
       COPY RMFRAMEF REPLACING LEADING ==RM-FRAME-F32== BY ==OFR==.
       COPY RMPRIN2F REPLACING LEADING ==RM-PRINCIPAL2-F32== BY ==OP==.
       COPY RMPCMAXF REPLACING LEADING ==RM-PC-MAX-F32== BY ==OM==.
       COPY RMPAIRF REPLACING LEADING ==RM-PAIR-F32== BY ==OPR==.
       COPY RMVEC3F REPLACING LEADING ==RM-VEC3-F32== BY ==DR==.
       COPY RMVEC3F REPLACING LEADING ==RM-VEC3-F32== BY ==DV==.
       COPY RMVEC3F REPLACING LEADING ==RM-VEC3-F32== BY ==AX==.
       COPY RMVEC3F REPLACING LEADING ==RM-VEC3-F32== BY ==OV==.
       01 MC-ALIGN-PADDING PIC X(4).
       COPY RMMCF.
       01 COVARIANCE-PTR USAGE POINTER.
       01 NORMALS-PTR USAGE POINTER.
       01 NORMAL-COUNT USAGE BINARY-DOUBLE UNSIGNED.
       01 RES-PATH PIC X(512).
       01 W PIC 9 VALUE 4.
       01 RC USAGE BINARY-LONG.
       01 ARGA.
          05 ARG USAGE COMP-1 OCCURS 1024.
       01 ARGB REDEFINES ARGA PIC X(4096).
      *> GnuCOBOL 3.2 passes a COMP-1 BY VALUE as a double, which the C
      *> function reads wrongly. Put the float in the low four bytes of an
      *> eight-byte item and pass that item as COMP-2 BY VALUE.
       01 FARGA.
          05 FA OCCURS 1024.
             10 FA-F USAGE COMP-1.
             10 FA-PAD PIC X(4).
       01 FVA REDEFINES FARGA.
          05 FV USAGE COMP-2 OCCURS 1024.
       01 WANTA.
          05 WANT USAGE COMP-2 OCCURS 32.
       01 CMPA.
          05 CMP USAGE COMP-1 OCCURS 32.
       01 CMPB REDEFINES CMPA PIC X(128).
       01 OUTA.
          05 OUT USAGE COMP-1 OCCURS 32.
       01 OUTB REDEFINES OUTA PIC X(128).
       01 HEX-ITEM.
          05 HEX-BYTES PIC X(8).
          05 HEX-VALUE REDEFINES HEX-BYTES USAGE COMP-2.
       01 HEX-TEXT PIC X(16).
       01 F-KIND PIC X(8).
       01 F-PREC PIC X(8).
       01 F-FUNC PIC X(8).
       01 F-CASE PIC X(80).
       01 F-ARGS PIC X(20000).
       01 F-RES PIC X(800).
       01 F-STATUS PIC X(16).
       01 F-FIELD PIC X(64).
       01 FN PIC 9(4).
       01 WANT-STATUS USAGE BINARY-LONG.
       01 GOT-FIELD PIC X(32).
       01 NARGS PIC 9(4).
       01 NRES PIC 9(4).
       01 NEND PIC 9(8).
       01 NROWS PIC 9(8) VALUE 0.
       01 NCASE PIC 9(8) VALUE 0.
       01 NBAD PIC 9(8) VALUE 0.
       01 I PIC 9(4).
       01 J PIC 9(4).
       01 HI-D PIC 9(4).
       01 LO-D PIC 9(4).
       01 BYTE-V PIC 9(4).
       01 SEEN-TABLE.
          05 SEEN PIC 9 OCCURS 31 VALUE 0.
       01 AT-END PIC 9 VALUE 0.
       01 OK-FLAG PIC 9.
       01 PRECISION-WANTED PIC X(8) VALUE "f32".
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT RES-PATH FROM ENVIRONMENT "RICEMATH_CONJUNCTION_RESULTS"
           IF RES-PATH = SPACES
               DISPLAY "RICEMATH_CONJUNCTION_RESULTS is not set"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           OPEN INPUT RESULTS
           PERFORM UNTIL AT-END = 1
               READ RESULTS
                   AT END MOVE 1 TO AT-END
                   NOT AT END PERFORM ONE-LINE
               END-READ
           END-PERFORM
           CLOSE RESULTS
           IF NEND NOT = NROWS
               DISPLAY "the END count differs from the number of rows"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 31
               IF SEEN(I) = 0
                   DISPLAY "a function has no case: " I
                   MOVE 1 TO RETURN-CODE
                   STOP RUN
               END-IF
           END-PERFORM
           IF NBAD NOT = 0
               DISPLAY "replay mismatch: " NBAD " cases"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           DISPLAY "replay: " NCASE " cases agree with the C library"
           STOP RUN.

       ONE-LINE.
           IF LINE-TEXT(1:4) = "END "
               MOVE FUNCTION NUMVAL(LINE-TEXT(5:20)) TO NEND
               EXIT PARAGRAPH
           END-IF
           IF LINE-TEXT(1:1) NOT = "R"
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO NROWS
           MOVE SPACES TO F-RES F-FIELD
           UNSTRING LINE-TEXT DELIMITED BY X"09" INTO
               F-KIND F-PREC F-FUNC F-CASE F-ARGS F-RES F-STATUS F-FIELD
           END-UNSTRING
           IF F-PREC NOT = PRECISION-WANTED
               EXIT PARAGRAPH
           END-IF
           MOVE FUNCTION NUMVAL(F-FUNC) TO FN
           IF FN > 30
               EXIT PARAGRAPH
           END-IF
           MOVE FUNCTION NUMVAL(F-STATUS) TO WANT-STATUS
           IF F-FIELD = "-"
               MOVE SPACES TO F-FIELD
           END-IF
           PERFORM LOAD-ARGS
           PERFORM LOAD-WANT
           MOVE LOW-VALUES TO OUTA
           MOVE LOW-VALUES TO RM-ERROR-DETAIL
           PERFORM CALL-FUNCTION
           ADD 1 TO NCASE
           COMPUTE I = FN + 1
           MOVE 1 TO SEEN(I)
           MOVE 1 TO OK-FLAG
           IF RM-ERROR-CODE NOT = WANT-STATUS
               MOVE 0 TO OK-FLAG
           END-IF
           IF OK-FLAG = 1 AND WANT-STATUS = 0
               IF OUTB(1:W * NRES) NOT = CMPB(1:W * NRES)
                   MOVE 0 TO OK-FLAG
               END-IF
           END-IF
           IF OK-FLAG = 1 AND WANT-STATUS NOT = 0
               MOVE RM-ERROR-FIELD TO GOT-FIELD
               INSPECT GOT-FIELD REPLACING ALL X"00" BY SPACE
               IF GOT-FIELD NOT = F-FIELD
                   MOVE 0 TO OK-FLAG
               END-IF
           END-IF
           IF OK-FLAG = 0
               ADD 1 TO NBAD
               DISPLAY "mismatch: function " FN " status "
                   RM-ERROR-CODE " wanted " WANT-STATUS " " F-CASE
           END-IF.

       LOAD-ARGS.
           MOVE 0 TO NARGS
           MOVE LOW-VALUES TO ARGA
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 1024
               IF F-ARGS((I - 1) * 17 + 1:1) NOT = SPACE
                   MOVE F-ARGS((I - 1) * 17 + 1:16) TO HEX-TEXT
                   PERFORM PARSE-HEX
                   MOVE HEX-VALUE TO ARG(I)
                   MOVE ARG(I) TO FA-F(I)
                   MOVE LOW-VALUES TO FA-PAD(I)
                   ADD 1 TO NARGS
               END-IF
           END-PERFORM.

       LOAD-WANT.
           MOVE 0 TO NRES
           MOVE LOW-VALUES TO WANTA
           MOVE LOW-VALUES TO CMPA
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 32
               IF F-RES((I - 1) * 17 + 1:1) NOT = SPACE
                   MOVE F-RES((I - 1) * 17 + 1:16) TO HEX-TEXT
                   PERFORM PARSE-HEX
                   MOVE HEX-VALUE TO WANT(I)
                   MOVE WANT(I) TO CMP(I)
                   ADD 1 TO NRES
               END-IF
           END-PERFORM.

      *> Sixteen hex digits (most significant first) become eight bytes
      *> in the byte order of this machine (little-endian).
       PARSE-HEX.
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 8
               PERFORM HEX-DIGIT-HI
               PERFORM HEX-DIGIT-LO
               COMPUTE BYTE-V = HI-D * 16 + LO-D
               MOVE FUNCTION CHAR(BYTE-V + 1) TO HEX-BYTES(9 - J:1)
           END-PERFORM.

       HEX-DIGIT-HI.
           COMPUTE HI-D = FUNCTION ORD(HEX-TEXT(J * 2 - 1:1)) - 1
           IF HI-D > 57
               COMPUTE HI-D = HI-D - 87
           ELSE
               COMPUTE HI-D = HI-D - 48
           END-IF.

       HEX-DIGIT-LO.
           COMPUTE LO-D = FUNCTION ORD(HEX-TEXT(J * 2:1)) - 1
           IF LO-D > 57
               COMPUTE LO-D = LO-D - 87
           ELSE
               COMPUTE LO-D = LO-D - 48
           END-IF.

       CALL-FUNCTION.
           EVALUATE FN
           WHEN 0
               MOVE ARGB(1:W * 6) TO S1
               MOVE ARGB(W * 6 + 1:W * 6) TO S2
               CALL "rm_conjunction_closest_approach_f32" USING
                   BY REFERENCE S1 S2 OA RM-ERROR-DETAIL RETURNING RC
               MOVE OA TO OUTB(1:W * 3)
           WHEN 1
               MOVE ARGB(1:W * 6) TO S1
               MOVE ARGB(W * 6 + 1:W * 6) TO S2
               CALL "rm_conjunction_encounter_frame_f32" USING
                   BY REFERENCE S1 S2 OFR RM-ERROR-DETAIL RETURNING RC
               MOVE OFR TO OUTB(1:W * 9)
           WHEN 2
               MOVE ARGB(1:W * 6) TO S1
               CALL "rm_conjunction_rtn_frame_f32" USING
                   BY REFERENCE S1 OFR RM-ERROR-DETAIL RETURNING RC
               MOVE OFR TO OUTB(1:W * 9)
           WHEN 3
               MOVE ARGB(1:W * 6) TO S1
               MOVE ARGB(W * 6 + 1:W * 6) TO C1
               CALL "rm_conjunction_cov_rtn_to_inertial_f32" USING
                   BY REFERENCE S1 C1 OC RM-ERROR-DETAIL RETURNING RC
               MOVE OC TO OUTB(1:W * 6)
           WHEN 4
               MOVE ARGB(1:W * 6) TO S1
               MOVE ARGB(W * 6 + 1:W * 6) TO C1
               CALL "rm_conjunction_cov_inertial_to_rtn_f32" USING
                   BY REFERENCE S1 C1 OC RM-ERROR-DETAIL RETURNING RC
               MOVE OC TO OUTB(1:W * 6)
           WHEN 5
               PERFORM LOAD-PLANE-ARGS
               CALL "rm_conjunction_encounter_plane_f32" USING
                   BY REFERENCE S1 S2 C1 C2 OE RM-ERROR-DETAIL
                   RETURNING RC
               MOVE OE TO OUTB(1:W * 5)
           WHEN 6
               CALL "rm_conjunction_principal_2d_f32" USING
                   BY VALUE FV(1) FV(2) FV(3)
                   BY REFERENCE OP RM-ERROR-DETAIL RETURNING RC
               MOVE OP TO OUTB(1:W * 3)
           WHEN 7
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_mahalanobis_2d_f32" USING
                   BY REFERENCE EN OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 8
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_small_radius_f32" USING
                   BY REFERENCE EN BY VALUE FV(6)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 9
               CALL "rm_conjunction_normal_interval_f32" USING
                   BY VALUE FV(1) FV(2)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 10
               CALL "rm_conjunction_normal_centred_f32" USING
                   BY VALUE FV(1) FV(2)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 11
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_foster_f32" USING
                   BY REFERENCE EN BY VALUE FV(6)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 12
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_chan_f32" USING
                   BY REFERENCE EN BY VALUE FV(6)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 13
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_equal_area_square_f32" USING
                   BY REFERENCE EN BY VALUE FV(6)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 14
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_max_small_radius_f32" USING
                   BY REFERENCE EN BY VALUE FV(6)
                   BY REFERENCE OM RM-ERROR-DETAIL RETURNING RC
               MOVE OM TO OUTB(1:W * 2)
           WHEN 15
               CALL "rm_conjunction_apsis_gap_f32" USING
                   BY VALUE FV(1) FV(2) FV(3) FV(4)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 16
               CALL "rm_conjunction_encounter_duration_f32" USING
                   BY VALUE FV(1) FV(2) FV(3)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 17
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_orientation_bounds_f32" USING
                   BY REFERENCE EN BY VALUE FV(6)
                   BY REFERENCE OPR RM-ERROR-DETAIL RETURNING RC
               MOVE OPR TO OUTB(1:W * 2)
           WHEN 18
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_max_major_axis_f32" USING
                   BY REFERENCE EN BY VALUE FV(6)
                   BY REFERENCE OM RM-ERROR-DETAIL RETURNING RC
               MOVE OM TO OUTB(1:W * 2)
           WHEN 19
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_max_orientation_scale_f32" USING
                   BY REFERENCE EN BY VALUE FV(6)
                   BY REFERENCE OM RM-ERROR-DETAIL RETURNING RC
               MOVE OM TO OUTB(1:W * 2)
           WHEN 20
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_small_radius_scaled_f32" USING
                   BY REFERENCE EN BY VALUE FV(6) FV(7)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 21
               MOVE ARGB(1:W * 5) TO EN
               CALL "rm_conjunction_pc_dilution_scales_f32" USING
                   BY REFERENCE EN BY VALUE FV(6) FV(7)
                   BY REFERENCE OPR RM-ERROR-DETAIL RETURNING RC
               MOVE OPR TO OUTB(1:W * 2)
           WHEN 22
               CALL "rm_conjunction_normal_upper_tail_f32" USING
                   BY VALUE FV(1)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 23
               CALL "rm_conjunction_normal_upper_quantile_f32" USING
                   BY VALUE FV(1)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 24
               CALL "rm_conjunction_normal_quantile_f32" USING
                   BY VALUE FV(1)
                   BY REFERENCE OUT(1) RM-ERROR-DETAIL RETURNING RC
           WHEN 25
               PERFORM LOAD-ELLIPSOID-ARGS
               CALL "rm_conjunction_ellipsoid_entry_exit_f32" USING
                   BY REFERENCE DR DV AX OPR RM-ERROR-DETAIL
                   RETURNING RC
               MOVE OPR TO OUTB(1:W * 2)
           WHEN 26
               PERFORM LOAD-ELLIPSOID-ARGS
               CALL "rm_conjunction_ellipsoid_duration_f32" USING
                   BY REFERENCE DR DV AX OUT(1) RM-ERROR-DETAIL
                   RETURNING RC
           WHEN 27
               PERFORM LOAD-PLANE-ARGS
               CALL "rm_conjunction_encounter_plane_rtn_f32" USING
                   BY REFERENCE S1 S2 C1 C2 OE RM-ERROR-DETAIL
                   RETURNING RC
               MOVE OE TO OUTB(1:W * 5)
           WHEN 28
               MOVE ARGB(1:W * 6) TO S1
               MOVE ARGB(W * 6 + 1:W * 6) TO S2
               CALL "rm_conjunction_relative_state_rtn_f32" USING
                   BY REFERENCE S1 S2 OS RM-ERROR-DETAIL RETURNING RC
               MOVE OS TO OUTB(1:W * 6)
           WHEN 29
               MOVE ARGB(1:W * 6) TO S1
               MOVE ARGB(W * 6 + 1:W * 6) TO S2
               CALL "rm_conjunction_miss_vector_rtn_f32" USING
                   BY REFERENCE S1 S2 OV RM-ERROR-DETAIL RETURNING RC
               MOVE OV TO OUTB(1:W * 3)
           WHEN 30
               MOVE ARGB(1:W * 6) TO S1
               SET COVARIANCE-PTR TO ADDRESS OF ARG(7)
               SET NORMALS-PTR TO ADDRESS OF ARG(45)
               COMPUTE NORMAL-COUNT = NARGS - 44
               CALL "rm_conjunction_pc_monte_carlo_f32" USING
                   BY REFERENCE S1
                   BY VALUE COVARIANCE-PTR FV(43)
                   BY VALUE NORMALS-PTR NORMAL-COUNT FV(44)
                   BY REFERENCE RM-MC RM-ERROR-DETAIL RETURNING RC
               MOVE RM-MC-HITS TO OUT(1)
               MOVE RM-MC-SAMPLES TO OUT(2)
               MOVE RM-MC-PC TO OUT(3)
               MOVE RM-MC-LO TO OUT(4)
               MOVE RM-MC-HI TO OUT(5)
           WHEN OTHER
               DISPLAY "unknown function number " FN
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-EVALUATE.

       LOAD-PLANE-ARGS.
           MOVE ARGB(1:W * 6) TO S1
           MOVE ARGB(W * 6 + 1:W * 6) TO S2
           MOVE ARGB(W * 12 + 1:W * 6) TO C1
           MOVE ARGB(W * 18 + 1:W * 6) TO C2.

       LOAD-ELLIPSOID-ARGS.
           MOVE ARGB(1:W * 3) TO DR
           MOVE ARGB(W * 3 + 1:W * 3) TO DV
           MOVE ARGB(W * 6 + 1:W * 3) TO AX.
