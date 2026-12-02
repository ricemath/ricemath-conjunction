package conjunction

// State holds position R in L and velocity V = dR/dt in L/t at a common epoch
// in one inertial frame. Consumers reject nonfinite components as InvalidInputError.
// This plain data type performs no validation on assignment.
type State[T Float] struct {
	R [3]T
	V [3]T
}

// Cov3 holds the symmetric position covariance [[Xx,Xy,Xz],[Xy,Yy,Yz],
// [Xz,Yz,Zz]] in L^2, in the State frame. Consumers require finite components,
// nonnegative diagonals and 2x2 principal minors (Xy^2 <= Xx*Yy, likewise Xz
// and Yz), returning InvalidInputError otherwise. Assignment performs no checks.
type Cov3[T Float] struct {
	Xx, Xy, Xz, Yy, Yz, Zz T
}

// Approach holds the closest approach on straight relative paths: T is time
// since epoch in t (possibly negative), Miss is minimum separation in L, and
// Speed = |v2-v1| in L/t. It stores results without checks or errors.
type Approach[T Float] struct {
	T, Miss, Speed T
}

// Frame holds dimensionless orthonormal vectors: Y follows v2-v1, X follows
// the miss vector, and Z = X cross Y. The encounter plane spans X and Z.
// At zero miss the construction follows PLAN.md C6. Storage has no errors.
type Frame[T Float] struct {
	X, Y, Z [3]T
}

// Encounter holds Gaussian mean (Xm,Zm) in L and covariance
// [[Sxx,Sxz],[Sxz,Szz]] in L^2 in the encounter plane. Consumers check fields
// in declaration order, then Sxx*Szz-Sxz*Sxz > 0; failures are InvalidInputError.
// Assignment performs no validation.
type Encounter[T Float] struct {
	Xm, Zm, Sxx, Sxz, Szz T
}

// Principal2 holds the ordered eigenvalues VarMajor >= VarMinor >= 0 in L^2
// of a symmetric 2x2 covariance and its major-axis Angle in (-pi/2,pi/2]
// radians from the first axis toward the second. Storage has no errors.
type Principal2[T Float] struct {
	VarMajor, VarMinor, Angle T
}

// PcMax holds the dimensionless maximum small-radius collision probability Pc
// over covariance K^2*C, with dimensionless standard-deviation scale K > 0.
// It stores results without validation or errors.
type PcMax[T Float] struct {
	Pc, K T
}
