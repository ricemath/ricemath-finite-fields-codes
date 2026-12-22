import com.ricemath.finitefieldscodes.FiniteFieldsCodes;

/** Plain Java binding regression tests. */
public final class BindingTest {
    private BindingTest() { }
    /** Run the checks. @param args unused */
    public static void main(String[] args) {
        if (FiniteFieldsCodes.hammingDecode(3, FiniteFieldsCodes.hammingEncode(3, 5) ^ 4).message() != 5) {
            throw new AssertionError("Hamming round trip");
        }
    }
}
