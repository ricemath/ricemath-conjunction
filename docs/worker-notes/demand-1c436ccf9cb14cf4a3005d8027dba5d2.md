Plan: check existing ada/tests fixture_reader, add libm ports + replay. Started.
Reader existed. Added Float_Ops (fabs, copysign, round, sqrt), Fixture_Replay, Test_Float_Ops. AUnit absent here: tests not run; lib builds, quick check ok.
Remaining: libm ports (exp, log, sin, ... for f32 and f64) are not written.
