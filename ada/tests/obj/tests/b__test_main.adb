pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_main.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_main.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E073 : Short_Integer; pragma Import (Ada, E073, "system__os_lib_E");
   E011 : Short_Integer; pragma Import (Ada, E011, "ada__exceptions_E");
   E015 : Short_Integer; pragma Import (Ada, E015, "system__soft_links_E");
   E024 : Short_Integer; pragma Import (Ada, E024, "system__exception_table_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "ada__containers_E");
   E068 : Short_Integer; pragma Import (Ada, E068, "ada__io_exceptions_E");
   E031 : Short_Integer; pragma Import (Ada, E031, "ada__numerics_E");
   E055 : Short_Integer; pragma Import (Ada, E055, "ada__strings_E");
   E057 : Short_Integer; pragma Import (Ada, E057, "ada__strings__maps_E");
   E060 : Short_Integer; pragma Import (Ada, E060, "ada__strings__maps__constants_E");
   E045 : Short_Integer; pragma Import (Ada, E045, "interfaces__c_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "system__exceptions_E");
   E084 : Short_Integer; pragma Import (Ada, E084, "system__object_reader_E");
   E050 : Short_Integer; pragma Import (Ada, E050, "system__dwarf_lines_E");
   E017 : Short_Integer; pragma Import (Ada, E017, "system__soft_links__initialize_E");
   E039 : Short_Integer; pragma Import (Ada, E039, "system__traceback__symbolic_E");
   E248 : Short_Integer; pragma Import (Ada, E248, "ada__assertions_E");
   E105 : Short_Integer; pragma Import (Ada, E105, "ada__strings__utf_encoding_E");
   E113 : Short_Integer; pragma Import (Ada, E113, "ada__tags_E");
   E103 : Short_Integer; pragma Import (Ada, E103, "ada__strings__text_buffers_E");
   E193 : Short_Integer; pragma Import (Ada, E193, "gnat_E");
   E125 : Short_Integer; pragma Import (Ada, E125, "ada__streams_E");
   E142 : Short_Integer; pragma Import (Ada, E142, "system__file_control_block_E");
   E141 : Short_Integer; pragma Import (Ada, E141, "system__finalization_root_E");
   E139 : Short_Integer; pragma Import (Ada, E139, "ada__finalization_E");
   E138 : Short_Integer; pragma Import (Ada, E138, "system__file_io_E");
   E188 : Short_Integer; pragma Import (Ada, E188, "system__storage_pools_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "system__finalization_masters_E");
   E216 : Short_Integer; pragma Import (Ada, E216, "system__storage_pools__subpools_E");
   E230 : Short_Integer; pragma Import (Ada, E230, "ada__strings__unbounded_E");
   E178 : Short_Integer; pragma Import (Ada, E178, "ada__calendar_E");
   E134 : Short_Integer; pragma Import (Ada, E134, "ada__text_io_E");
   E190 : Short_Integer; pragma Import (Ada, E190, "system__pool_global_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "aunit_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "aunit__memory_E");
   E168 : Short_Integer; pragma Import (Ada, E168, "aunit__memory__utils_E");
   E165 : Short_Integer; pragma Import (Ada, E165, "ada_containers__aunit_lists_E");
   E184 : Short_Integer; pragma Import (Ada, E184, "aunit__tests_E");
   E172 : Short_Integer; pragma Import (Ada, E172, "aunit__time_measure_E");
   E170 : Short_Integer; pragma Import (Ada, E170, "aunit__test_results_E");
   E163 : Short_Integer; pragma Import (Ada, E163, "aunit__assertions_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "aunit__test_filters_E");
   E161 : Short_Integer; pragma Import (Ada, E161, "aunit__simple_test_cases_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "aunit__reporter_E");
   E206 : Short_Integer; pragma Import (Ada, E206, "aunit__reporter__text_E");
   E275 : Short_Integer; pragma Import (Ada, E275, "aunit__test_cases_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "aunit__test_suites_E");
   E212 : Short_Integer; pragma Import (Ada, E212, "aunit__run_E");
   E238 : Short_Integer; pragma Import (Ada, E238, "fixture_reader_E");
   E252 : Short_Integer; pragma Import (Ada, E252, "fixture_replay_E");
   E254 : Short_Integer; pragma Import (Ada, E254, "ricemath_conjunction_E");
   E258 : Short_Integer; pragma Import (Ada, E258, "ricemath_conjunction__float_ops_E");
   E268 : Short_Integer; pragma Import (Ada, E268, "ricemath_conjunction__normal_E");
   E260 : Short_Integer; pragma Import (Ada, E260, "ricemath_conjunction__support_E");
   E279 : Short_Integer; pragma Import (Ada, E279, "ricemath_conjunction__approach_E");
   E264 : Short_Integer; pragma Import (Ada, E264, "ricemath_conjunction__chan_E");
   E281 : Short_Integer; pragma Import (Ada, E281, "ricemath_conjunction__encounter_E");
   E262 : Short_Integer; pragma Import (Ada, E262, "ricemath_conjunction__gauss2_E");
   E256 : Short_Integer; pragma Import (Ada, E256, "ricemath_conjunction__alfano_E");
   E266 : Short_Integer; pragma Import (Ada, E266, "ricemath_conjunction__foster_E");
   E270 : Short_Integer; pragma Import (Ada, E270, "ricemath_conjunction__screen_E");
   E272 : Short_Integer; pragma Import (Ada, E272, "ricemath_conjunction__square_E");
   E220 : Short_Integer; pragma Import (Ada, E220, "test_alfano_chan_E");
   E277 : Short_Integer; pragma Import (Ada, E277, "test_approach_encounter_E");
   E283 : Short_Integer; pragma Import (Ada, E283, "test_errors_E");
   E285 : Short_Integer; pragma Import (Ada, E285, "test_fixture_E");
   E287 : Short_Integer; pragma Import (Ada, E287, "test_float_ops_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      declare
         procedure F1;
         pragma Import (Ada, F1, "test_float_ops__finalize_body");
      begin
         E287 := E287 - 1;
         F1;
      end;
      declare
         procedure F2;
         pragma Import (Ada, F2, "test_float_ops__finalize_spec");
      begin
         F2;
      end;
      declare
         procedure F3;
         pragma Import (Ada, F3, "test_fixture__finalize_body");
      begin
         E285 := E285 - 1;
         F3;
      end;
      declare
         procedure F4;
         pragma Import (Ada, F4, "test_fixture__finalize_spec");
      begin
         F4;
      end;
      E283 := E283 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "test_errors__finalize_spec");
      begin
         F5;
      end;
      declare
         procedure F6;
         pragma Import (Ada, F6, "test_approach_encounter__finalize_body");
      begin
         E277 := E277 - 1;
         F6;
      end;
      declare
         procedure F7;
         pragma Import (Ada, F7, "test_approach_encounter__finalize_spec");
      begin
         F7;
      end;
      declare
         procedure F8;
         pragma Import (Ada, F8, "test_alfano_chan__finalize_body");
      begin
         E220 := E220 - 1;
         F8;
      end;
      declare
         procedure F9;
         pragma Import (Ada, F9, "test_alfano_chan__finalize_spec");
      begin
         F9;
      end;
      E238 := E238 - 1;
      declare
         procedure F10;
         pragma Import (Ada, F10, "fixture_reader__finalize_spec");
      begin
         F10;
      end;
      E214 := E214 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "aunit__test_suites__finalize_spec");
      begin
         F11;
      end;
      E275 := E275 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "aunit__test_cases__finalize_spec");
      begin
         F12;
      end;
      E206 := E206 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "aunit__reporter__text__finalize_spec");
      begin
         F13;
      end;
      E159 := E159 - 1;
      E161 := E161 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "aunit__simple_test_cases__finalize_spec");
      begin
         F14;
      end;
      declare
         procedure F15;
         pragma Import (Ada, F15, "aunit__test_filters__finalize_spec");
      begin
         F15;
      end;
      E163 := E163 - 1;
      declare
         procedure F16;
         pragma Import (Ada, F16, "aunit__assertions__finalize_spec");
      begin
         F16;
      end;
      E170 := E170 - 1;
      declare
         procedure F17;
         pragma Import (Ada, F17, "aunit__test_results__finalize_spec");
      begin
         F17;
      end;
      declare
         procedure F18;
         pragma Import (Ada, F18, "aunit__tests__finalize_spec");
      begin
         E184 := E184 - 1;
         F18;
      end;
      E190 := E190 - 1;
      declare
         procedure F19;
         pragma Import (Ada, F19, "system__pool_global__finalize_spec");
      begin
         F19;
      end;
      E134 := E134 - 1;
      declare
         procedure F20;
         pragma Import (Ada, F20, "ada__text_io__finalize_spec");
      begin
         F20;
      end;
      E230 := E230 - 1;
      declare
         procedure F21;
         pragma Import (Ada, F21, "ada__strings__unbounded__finalize_spec");
      begin
         F21;
      end;
      E216 := E216 - 1;
      declare
         procedure F22;
         pragma Import (Ada, F22, "system__storage_pools__subpools__finalize_spec");
      begin
         F22;
      end;
      E186 := E186 - 1;
      declare
         procedure F23;
         pragma Import (Ada, F23, "system__finalization_masters__finalize_spec");
      begin
         F23;
      end;
      declare
         procedure F24;
         pragma Import (Ada, F24, "system__file_io__finalize_body");
      begin
         E138 := E138 - 1;
         F24;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_S
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 10787 bytes)
