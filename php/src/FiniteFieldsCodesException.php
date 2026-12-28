<?php
declare(strict_types=1);
namespace RiceMath\FiniteFieldsCodes;

final class FiniteFieldsCodesException extends \RuntimeException
{
    public readonly Kind $kind;
    public readonly int $parameter;
    public readonly int $set;
    public readonly int $expected;
    public readonly int $found;
    public readonly int $index;
    public readonly float $expected_value;
    public readonly float $found_value;
    public readonly string $field;
    public readonly string $reason;

    public function __construct(int $code, ?\FFI\CData $detail = null, string $message = '')
    {
        $this->kind = Kind::tryFrom($code & 255) ?? Kind::UnknownError;
        $this->parameter = $code >> 8;
        $this->set = $detail === null ? 0 : $detail->set;
        $this->expected = $detail === null ? 0 : $detail->expected;
        $this->found = $detail === null ? 0 : $detail->found;
        $this->index = $detail === null ? 0 : $detail->index;
        $this->expected_value = $detail === null ? 0.0 : $detail->expected_value;
        $this->found_value = $detail === null ? 0.0 : $detail->found_value;
        $this->field = $detail === null ? '' : \FFI::string($detail->field);
        $this->reason = $detail === null ? $message : \FFI::string($detail->reason);
        parent::__construct($message !== '' ? $message :
            $this->kind->name . ': ' . $this->field . ': ' . $this->reason, $code);
    }
}
