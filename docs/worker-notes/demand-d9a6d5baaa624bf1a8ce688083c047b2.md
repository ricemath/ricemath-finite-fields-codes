Investigate equal-degree and complete factor replay failures from denser oracle inputs.
Add explicit generator regressions, then make the smallest exact-arithmetic correction.
Preserve existing replay results and run fixture checks plus the project gate.
Both reported panics compare replay row totals, after all exact value comparisons succeeded; investigating count checks rather than arithmetic.
Regression reproduced the exact (44, 5) versus (8, 5) panic before the fix; coverage now uses independent minimums and rejects missing value or error rows.
