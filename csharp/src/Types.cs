namespace RiceMath.Conjunction;

/// <summary>A 3-vector.</summary>
public readonly record struct Vec3(double X, double Y, double Z);

/// <summary>Position and velocity.</summary>
public readonly record struct State(Vec3 R, Vec3 V);

/// <summary>A symmetric 3x3 covariance (upper triangle).</summary>
public readonly record struct Cov3(double Xx, double Xy, double Xz, double Yy, double Yz, double Zz);

/// <summary>Time, miss distance and speed of the closest approach.</summary>
public readonly record struct Approach(double T, double Miss, double Speed);

/// <summary>Three axes.</summary>
public readonly record struct Frame(Vec3 X, Vec3 Y, Vec3 Z);

/// <summary>Encounter plane offsets and covariance.</summary>
public readonly record struct Encounter(double Xm, double Zm, double Sxx, double Sxz, double Szz);

/// <summary>Principal variances and angle.</summary>
public readonly record struct Principal2(double VarMajor, double VarMinor, double Angle);

/// <summary>Maximum probability and the scale at which it occurs.</summary>
public readonly record struct PcMax(double Pc, double K);

/// <summary>A low and a high value.</summary>
public readonly record struct Pair(double Lo, double Hi);

/// <summary>Monte Carlo result with a confidence interval.</summary>
public readonly record struct MonteCarlo(ulong Hits, ulong Samples, double Pc, double Lo, double Hi);

/// <summary>Single precision: a 3-vector.</summary>
public readonly record struct Vec3F32(float X, float Y, float Z);

/// <summary>Single precision: Position and velocity.</summary>
public readonly record struct StateF32(Vec3F32 R, Vec3F32 V);

/// <summary>Single precision: a symmetric 3x3 covariance (upper triangle).</summary>
public readonly record struct Cov3F32(float Xx, float Xy, float Xz, float Yy, float Yz, float Zz);

/// <summary>Single precision: Time, miss distance and speed of the closest approach.</summary>
public readonly record struct ApproachF32(float T, float Miss, float Speed);

/// <summary>Single precision: Three axes.</summary>
public readonly record struct FrameF32(Vec3F32 X, Vec3F32 Y, Vec3F32 Z);

/// <summary>Single precision: EncounterF32 plane offsets and covariance.</summary>
public readonly record struct EncounterF32(float Xm, float Zm, float Sxx, float Sxz, float Szz);

/// <summary>Single precision: Principal variances and angle.</summary>
public readonly record struct Principal2F32(float VarMajor, float VarMinor, float Angle);

/// <summary>Single precision: Maximum probability and the scale at which it occurs.</summary>
public readonly record struct PcMaxF32(float Pc, float K);

/// <summary>Single precision: a low and a high value.</summary>
public readonly record struct PairF32(float Lo, float Hi);

/// <summary>Single precision: Monte Carlo result with a confidence interval.</summary>
public readonly record struct MonteCarloF32(ulong Hits, ulong Samples, float Pc, float Lo, float Hi);
