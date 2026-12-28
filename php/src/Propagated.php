<?php

declare(strict_types=1);

namespace RiceMath\Conjunction;

/** The result of a propagation call: each output has a value, a standard deviation and a note. */
final readonly class Propagated
{
    /**
     * @param list<float> $values nominal value of each output
     * @param list<float> $stdDevs standard deviation of each output (NaN when unavailable)
     * @param list<int> $notes note of each output: 0 is clean (see Conjunction::noteText)
     * @param list<list<float>> $gradient derivative of each output (row) by each input (column)
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public array $gradient,
    ) {
    }

    /** Return the outputs as MeasuredOut objects. @return list<MeasuredOut> */
    public function outputs(): array
    {
        $list = [];
        foreach ($this->values as $k => $value) {
            $list[] = new MeasuredOut($value, $this->stdDevs[$k], $this->notes[$k]);
        }
        return $list;
    }

    /** Return the text of the note of one output. */
    public function noteText(int $output = 0): string
    {
        return Conjunction::noteText($this->notes[$output]);
    }

    /** Tell if an output has a note other than "none". */
    public function hasNote(int $output = 0): bool
    {
        return $this->notes[$output] !== 0;
    }
}
