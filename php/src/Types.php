<?php

// DO NOT EDIT. Made by python3 -I tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Conjunction;

/** The C struct rm_measured. */
final readonly class Measured
{
    public const CTYPE = 'rm_measured';
    public const FIELDS = ['value' => 'value', 'std_dev' => 'stdDev'];
    public const SHAPE = [];

    public function __construct(
        public float $value,
        public float $stdDev,
    ) {
    }
}

/** The C struct rm_measured_out. */
final readonly class MeasuredOut
{
    public const CTYPE = 'rm_measured_out';
    public const FIELDS = ['value' => 'value', 'std_dev' => 'stdDev', 'note' => 'note'];
    public const SHAPE = [];

    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
    ) {
    }
}

/** The C struct rm_measured_encounter. */
final readonly class MeasuredEncounter
{
    public const CTYPE = 'rm_measured_encounter';
    public const FIELDS = ['xm' => 'xm', 'zm' => 'zm', 'sxx' => 'sxx', 'sxz' => 'sxz', 'szz' => 'szz'];
    public const SHAPE = ['xm' => Measured::class, 'zm' => Measured::class, 'sxx' => Measured::class, 'sxz' => Measured::class, 'szz' => Measured::class];

    public function __construct(
        public Measured $xm,
        public Measured $zm,
        public Measured $sxx,
        public Measured $sxz,
        public Measured $szz,
    ) {
    }
}

/** The C struct rm_measured_pc_max_out. */
final readonly class MeasuredPcMaxOut
{
    public const CTYPE = 'rm_measured_pc_max_out';
    public const FIELDS = ['pc' => 'pc', 'k' => 'k'];
    public const SHAPE = ['pc' => MeasuredOut::class, 'k' => MeasuredOut::class];

    public function __construct(
        public MeasuredOut $pc,
        public MeasuredOut $k,
    ) {
    }
}

/** The C struct rm_measured_pair_out. */
final readonly class MeasuredPairOut
{
    public const CTYPE = 'rm_measured_pair_out';
    public const FIELDS = ['lo' => 'lo', 'hi' => 'hi'];
    public const SHAPE = ['lo' => MeasuredOut::class, 'hi' => MeasuredOut::class];

    public function __construct(
        public MeasuredOut $lo,
        public MeasuredOut $hi,
    ) {
    }
}

/** The C struct rm_measured_principal2_out. */
final readonly class MeasuredPrincipal2Out
{
    public const CTYPE = 'rm_measured_principal2_out';
    public const FIELDS = ['var_major' => 'varMajor', 'var_minor' => 'varMinor', 'angle' => 'angle'];
    public const SHAPE = ['var_major' => MeasuredOut::class, 'var_minor' => MeasuredOut::class, 'angle' => MeasuredOut::class];

    public function __construct(
        public MeasuredOut $varMajor,
        public MeasuredOut $varMinor,
        public MeasuredOut $angle,
    ) {
    }
}

/** The C struct rm_conjunction_state. */
final readonly class State
{
    public const CTYPE = 'rm_conjunction_state';
    public const FIELDS = ['r' => 'r', 'v' => 'v'];
    public const SHAPE = ['r' => 3, 'v' => 3];

    public function __construct(
        /** @var list<float> */
        public array $r,
        /** @var list<float> */
        public array $v,
    ) {
    }
}

/** The C struct rm_conjunction_cov3. */
final readonly class Cov3
{
    public const CTYPE = 'rm_conjunction_cov3';
    public const FIELDS = ['xx' => 'xx', 'xy' => 'xy', 'xz' => 'xz', 'yy' => 'yy', 'yz' => 'yz', 'zz' => 'zz'];
    public const SHAPE = [];

    public function __construct(
        public float $xx,
        public float $xy,
        public float $xz,
        public float $yy,
        public float $yz,
        public float $zz,
    ) {
    }
}

/** The C struct rm_conjunction_approach. */
final readonly class Approach
{
    public const CTYPE = 'rm_conjunction_approach';
    public const FIELDS = ['t' => 't', 'miss' => 'miss', 'speed' => 'speed'];
    public const SHAPE = [];

    public function __construct(
        public float $t,
        public float $miss,
        public float $speed,
    ) {
    }
}

/** The C struct rm_conjunction_frame. */
final readonly class Frame
{
    public const CTYPE = 'rm_conjunction_frame';
    public const FIELDS = ['x' => 'x', 'y' => 'y', 'z' => 'z'];
    public const SHAPE = ['x' => 3, 'y' => 3, 'z' => 3];

    public function __construct(
        /** @var list<float> */
        public array $x,
        /** @var list<float> */
        public array $y,
        /** @var list<float> */
        public array $z,
    ) {
    }
}

/** The C struct rm_conjunction_encounter. */
final readonly class Encounter
{
    public const CTYPE = 'rm_conjunction_encounter';
    public const FIELDS = ['xm' => 'xm', 'zm' => 'zm', 'sxx' => 'sxx', 'sxz' => 'sxz', 'szz' => 'szz'];
    public const SHAPE = [];

    public function __construct(
        public float $xm,
        public float $zm,
        public float $sxx,
        public float $sxz,
        public float $szz,
    ) {
    }
}

/** The C struct rm_conjunction_principal2. */
final readonly class Principal2
{
    public const CTYPE = 'rm_conjunction_principal2';
    public const FIELDS = ['var_major' => 'varMajor', 'var_minor' => 'varMinor', 'angle' => 'angle'];
    public const SHAPE = [];

    public function __construct(
        public float $varMajor,
        public float $varMinor,
        public float $angle,
    ) {
    }
}

/** The C struct rm_conjunction_pc_max. */
final readonly class PcMax
{
    public const CTYPE = 'rm_conjunction_pc_max';
    public const FIELDS = ['pc' => 'pc', 'k' => 'k'];
    public const SHAPE = [];

    public function __construct(
        public float $pc,
        public float $k,
    ) {
    }
}

/** The C struct rm_conjunction_pair. */
final readonly class Pair
{
    public const CTYPE = 'rm_conjunction_pair';
    public const FIELDS = ['lo' => 'lo', 'hi' => 'hi'];
    public const SHAPE = [];

    public function __construct(
        public float $lo,
        public float $hi,
    ) {
    }
}

/** The C struct rm_conjunction_vec3. */
final readonly class Vec3
{
    public const CTYPE = 'rm_conjunction_vec3';
    public const FIELDS = ['x' => 'x', 'y' => 'y', 'z' => 'z'];
    public const SHAPE = [];

    public function __construct(
        public float $x,
        public float $y,
        public float $z,
    ) {
    }
}

/** The C struct rm_conjunction_monte_carlo. */
final readonly class MonteCarlo
{
    public const CTYPE = 'rm_conjunction_monte_carlo';
    public const FIELDS = ['hits' => 'hits', 'samples' => 'samples', 'pc' => 'pc', 'lo' => 'lo', 'hi' => 'hi'];
    public const SHAPE = [];

    public function __construct(
        public int $hits,
        public int $samples,
        public float $pc,
        public float $lo,
        public float $hi,
    ) {
    }
}
