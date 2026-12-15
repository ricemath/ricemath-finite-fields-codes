with Ada.Characters.Handling;
with Ada.Direct_IO;
with Interfaces;
with Ada.Unchecked_Conversion;

package body Fixture_Reader
  with SPARK_Mode => Off
is
   use Field_Vectors;
   use type Ada.Containers.Count_Type;
   use type Interfaces.Unsigned_64;

   function Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);

   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Split (Line : String) return Field_Vectors.Vector;

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;

   function Parse (Data : String) return Table is
      Result   : Table;
      Have_Hdr : Boolean := False;
      Start    : Positive := Data'First;
      Number   : Natural := 0;
      Last     : Integer := Data'Last;

      procedure Line (First, Last : Integer);

      procedure Line (First, Last : Integer) is
         Last_Kept : Integer := Last;
      begin
         Number := Number + 1;
         if Last_Kept >= First and then Data (Last_Kept) = ASCII.CR then
            Last_Kept := Last_Kept - 1;
         end if;
         if Last_Kept >= First and then Data (First) = '#' then
            return;
         end if;
         declare
            Fields : constant Field_Vectors.Vector :=
              Split (Data (First .. Last_Kept));
         begin
            if not Have_Hdr then
               if Last_Kept < First then
                  raise Fixture_Error
                    with "fixture line" & Number'Image & ": empty header";
               end if;
               Result.Columns := Fields;
               Have_Hdr := True;
            elsif Fields.Length /= Result.Columns.Length then
               raise Fixture_Error
                 with
                   "fixture line"
                   & Number'Image
                   & ": got"
                   & Fields.Length'Image
                   & " fields, want"
                   & Result.Columns.Length'Image;
            else
               Result.Rows.Append (Fields);
            end if;
         end;
      end Line;
   begin
      --  A final line feed ends the last line; it does not start a new one.
      if Last >= Data'First and then Data (Last) = ASCII.LF then
         Last := Last - 1;
      end if;
      for I in Data'First .. Last loop
         if Data (I) = ASCII.LF then
            Line (Start, I - 1);
            Start := I + 1;
         end if;
      end loop;
      if Data'Length > 0 then
         Line (Start, Last);
      end if;
      if not Have_Hdr then
         raise Fixture_Error with "fixture header missing";
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      package Char_IO is new Ada.Direct_IO (Character);
      File : Char_IO.File_Type;
   begin
      Char_IO.Open (File, Char_IO.In_File, Path);
      declare
         Size : constant Natural := Natural (Char_IO.Size (File));
         Data : String (1 .. Size);
      begin
         for I in Data'Range loop
            Char_IO.Read (File, Data (I));
         end loop;
         Char_IO.Close (File);
         return Parse (Data);
      end;
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   function Field (T : Table; Row : Positive; Name : String) return String is
      C : constant Natural := Col (T, Name);
   begin
      if C = 0 then
         raise Fixture_Error with "no column " & Name;
      end if;
      return To_String (T.Rows (Row) (C));
   end Field;

   procedure Parse_Float
     (Item : String; Value : out Long_Float; Present : out Boolean)
   is
      Low : constant String := Ada.Characters.Handling.To_Lower (Item);
      Nan : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);
      Inf : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);
   begin
      Value := 0.0;
      Present := Low /= "-";
      if Low = "-" then
         null;  --  absent field
      elsif Low = "nan" then
         Value := Nan;
      elsif Low = "inf" or else Low = "+inf" then
         Value := Inf;
      elsif Low = "-inf" then
         Value := -Inf;
      else
         Value := Long_Float'Value (Item);
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Item;
   end Parse_Float;

   function Same_Bits (A, B : Long_Float) return Boolean is
   begin
      return (A /= A and then B /= B) or else Bits (A) = Bits (B);
   end Same_Bits;
end Fixture_Reader;
