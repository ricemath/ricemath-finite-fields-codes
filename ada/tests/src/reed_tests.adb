with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with AUnit.Assertions;             use AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Replay;
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Ricemath_Finite_Fields_Codes.Field;
with Ricemath_Finite_Fields_Codes.Poly;
with Ricemath_Finite_Fields_Codes.Reed_Muller;
with Ricemath_Finite_Fields_Codes.Reed_Solomon;
with Ricemath_Finite_Fields_Codes.Rs_Decode;

package body Reed_Tests is
   package RM renames Ricemath_Finite_Fields_Codes.Reed_Muller;
   package RS renames Ricemath_Finite_Fields_Codes.Reed_Solomon;
   package RD renames Ricemath_Finite_Fields_Codes.Rs_Decode;
   use type U32;
   use type U64;
   use type Poly.Vector;

   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Left));

   --  The value text of Key in a "k=v;k=v" argument string.
   function Arg (Args, Key : String) return String;
   function Arg (Args, Key : String) return String is
      Text  : constant String := ";" & Args;
      First : constant Natural :=
        Ada.Strings.Fixed.Index (Text, ";" & Key & "=");
      Last  : Natural;
   begin
      if First = 0 then
         return "";
      end if;
      Last := First + Key'Length + 2;
      while Last <= Text'Last and then Text (Last) /= ';' loop
         Last := Last + 1;
      end loop;
      return Text (First + Key'Length + 2 .. Last - 1);
   end Arg;

   function Number (Args, Key : String) return U64
   is (U64'Value (Arg (Args, Key)));

   --  Number of items in "[a,b,c]".
   function Items (S : String) return Natural;
   function Items (S : String) return Natural is
   begin
      if S = "[]" then
         return 0;
      end if;
      return Ada.Strings.Fixed.Count (S, ",") + 1;
   end Items;

   --  Item I (from 0) of "[a,b,c]" as text.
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

   function Soft_Of (S : String) return RM.Soft_Vector
   is ([for I in 0 .. Items (S) - 1 =>
          Interfaces.Integer_32'Value (Item (S, I))]);

   function Positions_Of (S : String) return RD.Position_Vector
   is ([for I in 0 .. Items (S) - 1 => Natural'Value (Item (S, I))]);

   function List (V : Poly.Vector; N : Natural) return String;
   function List (V : Poly.Vector; N : Natural) return String is
      Result : String (1 .. 12 * N + 2);
      Last   : Natural := 1;
   begin
      Result (1) := '[';
      for I in 0 .. N - 1 loop
         declare
            Text : constant String :=
              (if I = 0 then "" else ",") & Trim (V (V'First + I)'Image);
         begin
            Result (Last + 1 .. Last + Text'Length) := Text;
            Last := Last + Text'Length;
         end;
      end loop;
      Result (Last + 1) := ']';
      return Result (1 .. Last + 1);
   end List;

   function Error_Text (E : Error) return String;
   function Error_Text (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input    =>
            return "InvalidInput:" & Image (E.Name);

         when Buffer_Too_Small =>
            return "BufferTooSmall:" & Image (E.Buffer_Name);

         when Decoding_Failure =>
            return "DecodingFailure";

         when others           =>
            return E.Kind'Image;
      end case;
   end Error_Text;

   function Decoded_Text (R : RM.Decode_Result) return String
   is (if R.Status.Kind /= Ok
       then Error_Text (R.Status)
       else
         "codeword="
         & Trim (R.Value.Codeword'Image)
         & ";message="
         & Trim (R.Value.Message'Image)
         & ";errors="
         & Trim (R.Value.Errors'Image));

   function Evaluate_Rm
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate_Rm
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Name   : constant String := Fixture_Reader.Field (Data, Row, "function");
      Args   : constant String := Fixture_Reader.Field (Data, Row, "args");
      R      : constant U32 :=
        (if Arg (Args, "r") = "" then 0 else U32 (Number (Args, "r")));
      M      : constant U32 := U32 (Number (Args, "m"));
      Rows   : RM.U64_Vector (0 .. 63) := [others => 1];
      Count  : Natural;
      Status : Error;
   begin
      if Name = "reed_muller::rm_dimension" then
         declare
            D : constant RM.Dimension_Result := RM.Rm_Dimension (R, M);
         begin
            return
              (if D.Status.Kind /= Ok
               then Error_Text (D.Status)
               else "value=" & Trim (D.Value'Image));
         end;
      elsif Name = "reed_muller::rm_generator" then
         RM.Rm_Generator (R, M, Rows, Count, Status);
         if Status.Kind /= Ok then
            return Error_Text (Status);
         end if;
         Assert
           ((for all I in Count .. 63 => Rows (I) = 0), "rows after k are 0");
         declare
            Text : Ada.Strings.Unbounded.Unbounded_String :=
              Ada.Strings.Unbounded.To_Unbounded_String ("rows=[");
         begin
            for I in 0 .. Count - 1 loop
               Ada.Strings.Unbounded.Append
                 (Text, (if I = 0 then "" else ",") & Trim (Rows (I)'Image));
            end loop;
            return Ada.Strings.Unbounded.To_String (Text) & "]";
         end;
      elsif Name = "reed_muller::rm_encode" then
         declare
            W : constant RM.Word_Result :=
              RM.Rm_Encode (R, M, Number (Args, "message"));
         begin
            return
              (if W.Status.Kind /= Ok
               then Error_Text (W.Status)
               else "value=" & Trim (W.Value'Image));
         end;
      elsif Name = "reed_muller::rm_decode" then
         return Decoded_Text (RM.Rm_Decode (R, M, Number (Args, "word")));
      elsif Name = "reed_muller::rm1_decode_ml" then
         return Decoded_Text (RM.Rm1_Decode_Ml (M, Number (Args, "word")));
      end if;
      return
        Decoded_Text (RM.Rm1_Decode_Soft (M, Soft_Of (Arg (Args, "soft"))));
   end Evaluate_Rm;

   function Evaluate_Rs
     (Data : Fixture_Reader.Table; Row : Positive) return String;
   function Evaluate_Rs
     (Data : Fixture_Reader.Table; Row : Positive) return String
   is
      Name   : constant String := Fixture_Reader.Field (Data, Row, "function");
      Args   : constant String := Fixture_Reader.Field (Data, Row, "args");
      Made   : constant Field.Field_Result :=
        Field.New_Fp (U32 (Number (Args, "p")));
      N      : constant Natural := Natural (Number (Args, "n"));
      K      : constant Natural := Natural (Number (Args, "k"));
      Alpha  : constant U32 := U32 (Number (Args, "alpha"));
      Room   : constant Natural :=
        (if Arg (Args, "room") = ""
         then 64
         else Natural (Number (Args, "room")));
      Output : Poly.Vector (0 .. Room - 1) := [others => 7];
      Len    : Natural;
      Status : Error;
   begin
      Assert (Made.Status.Kind = Ok, "fixture prime");
      if Name = "reed_solomon::rs_generator" then
         RS.Rs_Generator (Made.Value, N, K, Alpha, Output, Len, Status);
         return
           (if Status.Kind /= Ok
            then Error_Text (Status)
            else "out=" & List (Output, Len));
      elsif Name = "reed_solomon::rs_encode" then
         RS.Rs_Encode
           (Made.Value,
            N,
            K,
            Alpha,
            Vector_Of (Arg (Args, "message")),
            Output,
            Status);
         return
           (if Status.Kind /= Ok
            then Error_Text (Status)
            else "out=" & List (Output, N));
      elsif Name = "reed_solomon::rs_syndromes" then
         RS.Rs_Syndromes
           (Made.Value,
            N,
            K,
            Alpha,
            Vector_Of (Arg (Args, "word")),
            Output,
            Status);
         return
           (if Status.Kind /= Ok
            then Error_Text (Status)
            else "out=" & List (Output, N - K));
      end if;
      declare
         Erasures : constant RD.Position_Vector :=
           (if Arg (Args, "erasures") = ""
            then RD.No_Erasures
            else Positions_Of (Arg (Args, "erasures")));
      begin
         RD.Rs_Decode_Erasures
           (Made.Value,
            N,
            K,
            Alpha,
            Vector_Of (Arg (Args, "word")),
            Erasures,
            Output,
            Len,
            Status);
      end;
      if Status.Kind /= Ok then
         return Error_Text (Status);
      end if;
      Assert ((for all I in N .. Room - 1 => Output (I) = 0), "zero tail");
      return "out=" & List (Output, N) & ";errors=" & Trim (Len'Image);
   end Evaluate_Rs;

   procedure Replay_Rows
     (Data : Fixture_Reader.Table;
      Name : String;
      Item : Replay.Row_Function;
      Rows : Natural);
   procedure Replay_Rows
     (Data : Fixture_Reader.Table;
      Name : String;
      Item : Replay.Row_Function;
      Rows : Natural)
   is
      Seen, Failed : Natural;
   begin
      Replay.Run (Data, Name, Item, Seen, Failed);
      Assert (Failed = 0, Name & ": every row passes");
      Assert (Rows = 0 or else Seen = Rows, Name & ": row count");
      Assert (Seen > 0, Name & ": has rows");
   end Replay_Rows;

   --  Ports of the Rust tests: code properties on small codes.
   procedure Reed_Muller_Properties;
   procedure Reed_Muller_Properties is
      Rows : RM.U64_Vector (0 .. 63);
      K    : Natural;
      E    : Error;
   begin
      --  Given r > m or m = 0, then m is checked first, then r.
      Assert
        (Error_Text (RM.Rm_Dimension (7, 0).Status) = "InvalidInput:m",
         "m first");
      Assert
        (Error_Text (RM.Rm_Dimension (3, 2).Status) = "InvalidInput:r", "r");
      declare
         Small : RM.U64_Vector (0 .. 1) := [others => 0];
      begin
         RM.Rm_Generator (1, 3, Small, K, E);
         Assert (Error_Text (E) = "BufferTooSmall:rows", "rows too small");
      end;
      --  Given any (r, m) with m <= 4, every message encodes to a word that
      --  Reed decoding returns, and one flip is fixed when r < m.
      for M in U32 range 1 .. 4 loop
         for R in U32 range 0 .. M loop
            RM.Rm_Generator (R, M, Rows, K, E);
            Assert (E.Kind = Ok, "generator");
            for Message in U64 range 0 .. U64'Min (2**K - 1, 255) loop
               declare
                  C : constant U64 := RM.Rm_Encode (R, M, Message).Value;
                  D : constant RM.Decode_Result := RM.Rm_Decode (R, M, C);
               begin
                  Assert
                    (D.Status.Kind = Ok and then D.Value = (C, Message, 0),
                     "clean round trip");
                  if R < M and then M - R >= 2 then
                     for Bit in 0 .. 2**Natural (M) - 1 loop
                        Assert
                          (RM.Rm_Decode
                             (R, M, C xor Interfaces.Shift_Left (1, Bit))
                             .Value
                           = (C, Message, 1),
                           "one flip is corrected");
                     end loop;
                  end if;
               end;
            end loop;
         end loop;
      end loop;
   end Reed_Muller_Properties;

   procedure Reed_Solomon_Properties;
   procedure Reed_Solomon_Properties is
      F      : constant Fp := Field.New_Fp (7).Value;
      Output : Poly.Vector (0 .. 63) := [others => 0];
      Syn    : Poly.Vector (0 .. 63) := [others => 0];
      Back   : Poly.Vector (0 .. 63) := [others => 0];
      Count  : Natural;
      E      : Error;
   begin
      --  Given GF(7), n = 6, k = 2, alpha = 3, every single error is fixed.
      RS.Rs_Encode (F, 6, 2, 3, [1, 4], Output, E);
      Assert
        (E.Kind = Ok and then Output (0 .. 5) = [6, 5, 2, 0, 1, 4], "encode");
      RS.Rs_Syndromes (F, 6, 2, 3, Output (0 .. 5), Syn, E);
      Assert (E.Kind = Ok and then (for all X of Syn => X = 0), "codeword");
      for Position in 0 .. 5 loop
         for Step in U32 range 1 .. 6 loop
            declare
               Word : Poly.Vector := Output (0 .. 5);
            begin
               Word (Position) := (Word (Position) + Step) mod 7;
               RD.Rs_Decode (F, 6, 2, 3, Word, Back, Count, E);
               Assert
                 (E.Kind = Ok
                  and then Count = 1
                  and then Back (0 .. 5) = Output (0 .. 5),
                  "single error corrected");
            end;
         end loop;
      end loop;
      --  Given a bad alpha, n, or k, then n, k and alpha are checked in order.
      RS.Rs_Syndromes (F, 6, 2, 2, Output (0 .. 5), Syn, E);
      Assert (Error_Text (E) = "InvalidInput:alpha", "alpha order");
      RS.Rs_Syndromes (F, 1, 2, 3, Output (0 .. 5), Syn, E);
      Assert (Error_Text (E) = "InvalidInput:n", "n first");
      RS.Rs_Syndromes (F, 6, 6, 3, Output (0 .. 5), Syn, E);
      Assert (Error_Text (E) = "InvalidInput:k", "k second");
      --  Given a short output, Buffer_Too_Small names out.
      RD.Rs_Decode (F, 6, 2, 3, Output (0 .. 5), Back (0 .. 4), Count, E);
      Assert (Error_Text (E) = "BufferTooSmall:out", "decode out size");
   end Reed_Solomon_Properties;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Values : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/fixtures/values.tsv");
      Rm1    : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/rm1_ml.tsv");
      Erased : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/rs_erasures.tsv");
   begin
      --  Given the fixture rows of the three modules, every row replays
      --  exactly, errors by kind and input name.
      Replay_Rows
        (Values, "reed_muller::rm_dimension", Evaluate_Rm'Access, 18);
      Replay_Rows
        (Values, "reed_muller::rm_generator", Evaluate_Rm'Access, 15);
      Replay_Rows (Values, "reed_muller::rm_encode", Evaluate_Rm'Access, 64);
      Replay_Rows (Values, "reed_muller::rm_decode", Evaluate_Rm'Access, 137);
      Replay_Rows (Rm1, "reed_muller::rm1_decode_ml", Evaluate_Rm'Access, 0);
      Replay_Rows (Rm1, "reed_muller::rm1_decode_soft", Evaluate_Rm'Access, 0);
      Replay_Rows
        (Values, "reed_solomon::rs_generator", Evaluate_Rs'Access, 16);
      Replay_Rows (Values, "reed_solomon::rs_encode", Evaluate_Rs'Access, 28);
      Replay_Rows
        (Values, "reed_solomon::rs_syndromes", Evaluate_Rs'Access, 124);
      Replay_Rows (Values, "rs_decode::rs_decode", Evaluate_Rs'Access, 124);
      Replay_Rows
        (Erased, "rs_decode::rs_decode_erasures", Evaluate_Rs'Access, 0);
      Reed_Muller_Properties;
      Reed_Solomon_Properties;
   end Run;
end Reed_Tests;
