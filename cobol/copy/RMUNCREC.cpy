      *> Buffers of an uncertain call (at most 7 inputs and 3 outputs). Copy it with
      *> COPY RMUNCREC REPLACING LEADING ==RM-UNC== BY ==NAME==.
      *> VAL and STD are the inputs, COR is n * n row-major (only when you pass it),
      *> OVAL, OSTD and NOTE are the outputs, GRAD is outputs * inputs row-major.
       01 RM-UNC.
          05 RM-UNC-VAL USAGE COMP-2 OCCURS 7.
          05 RM-UNC-STD USAGE COMP-2 OCCURS 7.
          05 RM-UNC-COR USAGE COMP-2 OCCURS 49.
          05 RM-UNC-OVAL USAGE COMP-2 OCCURS 3.
          05 RM-UNC-OSTD USAGE COMP-2 OCCURS 3.
          05 RM-UNC-GRAD USAGE COMP-2 OCCURS 21.
          05 RM-UNC-NOTE USAGE BINARY-LONG OCCURS 3.
