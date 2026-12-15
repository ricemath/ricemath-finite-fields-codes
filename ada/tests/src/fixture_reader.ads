with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

--  Test code. Reads the tab-separated fixture files of tests/fixtures/.
--  Rules as in tests/common/ and the Go reader: lines that start with '#'
--  are comments, the first other line holds the column names, and every row
--  has as many fields as the header. A bad line raises Fixture_Error and the
--  message names the line number.
package Fixture_Reader
  with SPARK_Mode => Off  --  Test code: containers and exceptions.
is
   use Ada.Strings.Unbounded;

   Fixture_Error : exception;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);

   package Row_Vectors is new
     Ada.Containers.Vectors (Positive, Field_Vectors.Vector, Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Read a file. Raises Fixture_Error for a bad line or a missing header.
   function Read (Path : String) return Table;

   --  Read a table from the text of a file.
   function Parse (Data : String) return Table;

   --  Index of a column, or 0 when it is absent.
   function Col (T : Table; Name : String) return Natural;

   --  The field of a row, by column name. Raises Fixture_Error if absent.
   function Field (T : Table; Row : Positive; Name : String) return String;

   --  A number. "nan", "inf", "+inf" and "-inf" are accepted. "-" is absent.
   procedure Parse_Float
     (Item : String; Value : out Long_Float; Present : out Boolean);

   --  True when the two numbers have the same bits (two NaN are equal here).
   function Same_Bits (A, B : Long_Float) return Boolean;
end Fixture_Reader;
