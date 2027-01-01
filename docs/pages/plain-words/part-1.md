# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### qr_generators

**In plain words:** Gives a pair of rules for adding error-checking bits to messages made of zeros and ones. Use either rule with the cyclic encoder when preparing data for transmission.

### cyclic_encode

**In plain words:** Gives you a message with added check bits while keeping the original message intact. Use it when preparing data for transmission with a chosen cyclic coding rule.

### count_irreducible

**In plain words:** Counts expressions of a chosen size that cannot be broken into smaller factors using your number system. Use it to gauge the choices before searching for a rule to build a larger number system.

### count_primitive

**In plain words:** Counts rules of a chosen size that let repeated multiplication cycle through every nonzero value in a number system. Use it to gauge the choices before searching for such a rule.

### rm1_decode_ml

**In plain words:** Finds the valid encoded message that differs in the fewest bit positions from the received data. Use it with the supported coding scheme when a receiver has already decided each bit is zero or one.

### rm1_decode_soft

**In plain words:** Finds the valid encoded message that best matches the receiver's confidence in each bit. Use it with the supported coding scheme when some received bits are more reliable than others.

### rs_decode_erasures

**In plain words:** Repairs a coded message with both wrong values and known missing positions, within the code's repair limit. Use it when receiving damaged data and you can mark which positions are missing.

### m

**In plain words:** Tells you how many bits each value in the chosen number system needs. Use this when reserving space for data values or lookup tables.

### polynomial

**In plain words:** Gives the stored bit pattern that keeps multiplication results within the chosen number system. Use it when saving or displaying that system's arithmetic rule.

### fill_tables

**In plain words:** Builds lookup tables for multiplication in the chosen number system. Use it before repeated calculations when you want to look up results rather than work them out each time.

### mul_tables

**In plain words:** Gives the product of values in the chosen number system using lookup tables you already built. Use it during repeated calculations after preparing the tables for that system.
