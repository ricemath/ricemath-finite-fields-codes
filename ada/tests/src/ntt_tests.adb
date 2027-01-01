with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Strings.Unbounded;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Field;
with Ricemath_Finite_Fields_Codes.Ntt;
with Ricemath_Finite_Fields_Codes.Poly;

package body Ntt_Tests is
   package Fld renames Ricemath_Finite_Fields_Codes.Field;
   use type U64;
   use type Poly.Vector;

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Left));

   function Arg (Args, Key : String) return String;
   function Arg (Args, Key : String) return String is
      Text  : constant String := ";" & Args;
      First : constant Natural :=
        Ada.Strings.Fixed.Index (Text, ";" & Key & "=");
      Last  : Natural;
   begin
      Last := First + Key'Length + 2;
      while Last <= Text'Last and then Text (Last) /= ';' loop
         Last := Last + 1;
      end loop;
      return Text (First + Key'Length + 2 .. Last - 1);
   end Arg;

   function Items (S : String) return Natural
   is (if S = "[]" then 0 else Ada.Strings.Fixed.Count (S, ",") + 1);

   function Item (S : String; I : Natural) return String;
   function Item (S : String; I : Natural) return String is
      First : Natural := S'First + 1;
      Seen  : Natural := 0;
      Last  : Natural;
   begin
      while Seen < I loop
         if S (First) = ',' then
            Seen := Seen + 1;
         end if;
         First := First + 1;
      end loop;
      Last := First;
      while S (Last) /= ',' and then S (Last) /= ']' loop
         Last := Last + 1;
      end loop;
      return S (First .. Last - 1);
   end Item;

   function Vector_Of (S : String) return Poly.Vector
   is ([for I in 0 .. Items (S) - 1 => U32'Value (Item (S, I))]);

   function Error_Text (E : Error) return String
   is (case E.Kind is
         when Invalid_Input    => "InvalidInput:" & Image (E.Name),
         when Buffer_Too_Small => "BufferTooSmall:" & Image (E.Buffer_Name),
         when Overflow         => "Overflow",
         when others           => E.Kind'Image);

   function List (V : Poly.Vector) return String;
   function List (V : Poly.Vector) return String is
      Text : Ada.Strings.Unbounded.Unbounded_String :=
        Ada.Strings.Unbounded.To_Unbounded_String ("[");
   begin
      for I in V'Range loop
         Ada.Strings.Unbounded.Append
           (Text, (if I = V'First then "" else ",") & Trim (V (I)'Image));
      end loop;
      Ada.Strings.Unbounded.Append (Text, "]");
      return Ada.Strings.Unbounded.To_String (Text);
   end List;

   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Name   : constant String := Fixture_Reader.Field (Data, Row, "function");
      Args   : constant String := Fixture_Reader.Field (Data, Row, "args");
      Field  : constant Fld.Field_Result :=
        Fld.New_Fp (U32'Value (Arg (Args, "p")));
      Status : Error;
   begin
      if Field.Status.Kind /= Ok then
         return Error_Text (Field.Status);
      end if;
      if Name = "ntt::ntt_root" then
         declare
            R : constant Fld.Element_Result :=
              Ntt.Ntt_Root (Field.Value, Natural'Value (Arg (Args, "n")));
         begin
            return
              (if R.Status.Kind /= Ok
               then Error_Text (R.Status)
               else "out=[" & Trim (R.Value'Image) & "]");
         end;
      end if;
      if Name = "ntt::convolve_mod" then
         declare
            Output  : Poly.Vector (0 .. 1023) := [others => 0];
            Scratch : Poly.Vector (0 .. 1023) := [others => 0];
            Size    : Natural;
         begin
            Ntt.Convolve_Mod
              (Field.Value,
               Vector_Of (Arg (Args, "a")),
               Vector_Of (Arg (Args, "b")),
               Output,
               Scratch,
               Size,
               Status);
            return
              (if Status.Kind /= Ok
               then Error_Text (Status)
               else "out=" & List (Output (0 .. Size - 1)));
         end;
      end if;
      declare
         Buffer : Poly.Vector := Vector_Of (Arg (Args, "data"));
         Root   : constant U32 := U32'Value (Arg (Args, "root"));
      begin
         if Name = "ntt::ntt" then
            Ntt.Ntt (Field.Value, Buffer, Root, Status);
         else
            Ntt.Intt (Field.Value, Buffer, Root, Status);
         end if;
         return
           (if Status.Kind /= Ok
            then Error_Text (Status)
            else "out=" & List (Buffer));
      end;
   end Evaluate;

   procedure Replay_Rows
     (Data : Fixture_Reader.Table; Name : String; Rows : Natural);
   procedure Replay_Rows
     (Data : Fixture_Reader.Table; Name : String; Rows : Natural)
   is
      Seen, Failed : Natural;
   begin
      Replay.Run (Data, Name, Evaluate'Access, Seen, Failed);
      Assert (Failed = 0, Name & ": every row passes");
      Assert (Seen = Rows, Name & ": row count");
   end Replay_Rows;

   --  True when the page holds this exact line.
   function Page_Has (Line : String) return Boolean;
   function Page_Has (Line : String) return Boolean is
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "docs/ada.md");
      while not Found and then not Ada.Text_IO.End_Of_File (File) loop
         Found := Ada.Text_IO.Get_Line (File) = Line;
      end loop;
      Ada.Text_IO.Close (File);
      return Found;
   end Page_Has;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Values : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/ntt.tsv");
   begin
      --  Given the shared fixture rows, every row replays exactly.
      Replay_Rows (Values, "ntt::ntt", 93);
      Replay_Rows (Values, "ntt::intt", 90);
      Replay_Rows (Values, "ntt::convolve_mod", 30);
      Replay_Rows
        (Fixture_Reader.Read ("tests/data/ntt_more.tsv"), "ntt::ntt_root", 21);
      --  Given invalid lengths, root selection returns an n error.
      for N in 0 .. 32 loop
         if N in 0 | 3 | 32 then
            Assert
              (Ntt.Ntt_Root ((P => 17), N).Status.Kind = Invalid_Input,
               "root rejects invalid length");
         end if;
      end loop;
      --  Given the examples of the Ada page, the calls give the stated values.
      declare
         F      : constant Fp := Fld.New_Fp (17).Value;
         Data   : Poly.Vector := [1, 2, 3, 4];
         Output : Poly.Vector (0 .. 3) := [others => 0];
         Spare  : Poly.Vector (0 .. 3) := [others => 0];
         Length : Natural;
         Status : Error;
      begin
         Ntt.Ntt (F, Data, 4, Status);
         Assert (Data = [10, 7, 15, 6], "page: Ntt");
         Assert
           (Page_Has
              ("Ntt.Ntt (F, Data, 4, Status);  --  Data is [10, 7, 15, 6]"),
            "page text Ntt");
         Ntt.Intt (F, Data, 4, Status);
         Assert (Data = [1, 2, 3, 4], "page: Intt");
         Assert
           (Page_Has
              ("Ntt.Intt (F, Data, 4, Status);  --  Data is [1, 2, 3, 4]"),
            "page text Intt");
         Ntt.Convolve_Mod
           (F, [1, 6], [16, 4, 9], Output, Spare, Length, Status);
         Assert
           (Length = 4 and then Output = [16, 15, 16, 3],
            "page: Convolve_Mod");
         Assert
           (Page_Has
              ("--  Length is 4 and Output (0 .. 3) is [16, 15, 16, 3]"),
            "page text Convolve_Mod");
      end;
      --  Given a modulus near 2**31, the round trip is exact and a value
      --  not below p is an error, never rounded.
      declare
         F      : constant Fp := Fld.New_Fp (2013265921).Value;
         Root   : constant U32 :=
           Fld.Pow (F, Fld.Primitive_Root (F), (2013265921 - 1) / 4);
         Data   : Poly.Vector (0 .. 3) :=
           [2013265920, 2013265919, 2013265918, 2013265917];
         Status : Error;
      begin
         Ntt.Ntt (F, Data, Root, Status);
         Assert (Status.Kind = Ok, "ntt");
         Ntt.Intt (F, Data, Root, Status);
         Assert (Status.Kind = Ok, "intt");
         Assert
           (Data = [2013265920, 2013265919, 2013265918, 2013265917],
            "exact round trip");
         Data := [2013265921, 0, 0, 0];
         Ntt.Ntt (F, Data, Root, Status);
         Assert (Error_Text (Status) = "InvalidInput:data", "value at p");
      end;
   end Run;
end Ntt_Tests;
