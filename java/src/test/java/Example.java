import com.ricemath.finitefieldscodes.FiniteFieldsCodes;
import com.ricemath.finitefieldscodes.FiniteFieldsCodesException;

/** The complete user-page example. */
public final class Example {
    private Example() { }
    /** Run the example. @param args unused */
    public static void main(String[] args) {
        long word = FiniteFieldsCodes.hammingEncode(3, 5);
        var decoded = FiniteFieldsCodes.hammingDecode(3, word ^ 4);
        System.out.println(word + " " + decoded.message() + " " + decoded.errors());
        try {
            FiniteFieldsCodes.hammingEncode(7, 1);
        } catch (FiniteFieldsCodesException error) {
            System.out.println(error);
        }
    }
}
