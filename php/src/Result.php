<?php
declare(strict_types=1);
namespace RiceMath\FiniteFieldsCodes;

/** A copied result: fields contain PHP integers, lists or other immutable results. */
final readonly class Result
{
    public function __construct(public array $fields) {}

    public function __get(string $name): mixed
    {
        if (!array_key_exists($name, $this->fields)) {
            throw new \OutOfBoundsException('Unknown result field: ' . $name);
        }
        return $this->fields[$name];
    }
}
