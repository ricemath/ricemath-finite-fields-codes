<?php
declare(strict_types=1);
namespace RiceMath\FiniteFieldsCodes;

enum Kind: int
{
    case InvalidInput = 1;
    case BufferTooSmall = 2;
    case NoInverse = 3;
    case NoValue = 4;
    case Overflow = 5;
    case DecodingFailure = 6;
    case NullPointer = 7;
    case Panic = 8;
    case UnknownError = 9;
}
