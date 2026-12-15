package body Ricemath_Finite_Fields_Codes.Reed_Muller
  with SPARK_Mode => Off
is
   use type U32;
   use type U64;
   use type Interfaces.Integer_32;

   type Mask_Array is array (0 .. 63) of U32;
   type Score_Array is array (0 .. 63) of Long_Long_Integer;

   Ok_Status : constant Error := (Kind => Ok);

   function Count_Ones (X : U64) return Natural;
   function Count_Ones (X : U64) return Natural is
      V : U64 := X;
      N : Natural := 0;
   begin
      while V /= 0 loop
         N := N + Natural (V and 1);
         V := Interfaces.Shift_Right (V, 1);
      end loop;
      return N;
   end Count_Ones;

   function Check_Rm (R, M : U32) return Error;
   function Check_Rm (R, M : U32) return Error is
   begin
      if M not in 1 .. 6 then
         return Invalid ("m", "must be in 1..=6");
      elsif R > M then
         return Invalid ("r", "must be at most m");
      end if;
      return Ok_Status;
   end Check_Rm;

   function Reverse_Bits (X : U32; M : U32) return U32;
   function Reverse_Bits (X : U32; M : U32) return U32 is
      Result : U32 := 0;
   begin
      for I in 0 .. Natural (M) - 1 loop
         if (Interfaces.Shift_Right (X, I) and 1) = 1 then
            Result := Result or Interfaces.Shift_Left (1, Natural (M) - 1 - I);
         end if;
      end loop;
      return Result;
   end Reverse_Bits;

   --  Monomial masks in the documented order; N is the dimension k.
   procedure Monomials (R, M : U32; Masks : out Mask_Array; N : out Natural);
   procedure Monomials (R, M : U32; Masks : out Mask_Array; N : out Natural) is
   begin
      Masks := [others => 0];
      N := 0;
      for S in 0 .. R loop
         for Rev in reverse U32 range 0 .. 2**Natural (M) - 1 loop
            if U32 (Count_Ones (U64 (Rev))) = S then
               Masks (N) := Reverse_Bits (Rev, M);
               N := N + 1;
            end if;
         end loop;
      end loop;
   end Monomials;

   function Row_Of (Mask, M : U32) return U64;
   function Row_Of (Mask, M : U32) return U64 is
      Row : U64 := 0;
   begin
      for J in U32 range 0 .. 2**Natural (M) - 1 loop
         if (J and Mask) = Mask then
            Row := Row or Interfaces.Shift_Left (1, Natural (J));
         end if;
      end loop;
      return Row;
   end Row_Of;

   function Rm_Dimension (R, M : U32) return Dimension_Result is
      E     : constant Error := Check_Rm (R, M);
      Masks : Mask_Array;
      K     : Natural;
   begin
      if E.Kind /= Ok then
         return (Value => 0, Status => E);
      end if;
      Monomials (R, M, Masks, K);
      return (Value => U32 (K), Status => Ok_Status);
   end Rm_Dimension;

   procedure Rm_Generator
     (R, M   : U32;
      Rows   : in out U64_Vector;
      Count  : out Natural;
      Status : out Error)
   is
      Masks : Mask_Array;
   begin
      Count := 0;
      Status := Check_Rm (R, M);
      if Status.Kind /= Ok then
         return;
      end if;
      Monomials (R, M, Masks, Count);
      if Rows'Length < Count then
         Status :=
           Buffer_Too_Small_Error
             ("rows", Ricemath_Finite_Fields_Codes.Count (Count));
         Count := 0;
         return;
      end if;
      for I in Rows'Range loop
         if I - Rows'First < Count then
            Rows (I) := Row_Of (Masks (I - Rows'First), M);
         else
            Rows (I) := 0;
         end if;
      end loop;
   end Rm_Generator;

   function Rm_Encode (R, M : U32; Message : U64) return Word_Result is
      E     : constant Error := Check_Rm (R, M);
      Masks : Mask_Array;
      K     : Natural;
      Word  : U64 := 0;
   begin
      if E.Kind /= Ok then
         return (Value => 0, Status => E);
      end if;
      Monomials (R, M, Masks, K);
      if K < 64 and then Interfaces.Shift_Right (Message, K) /= 0 then
         return (0, Invalid ("message", "must be below 2^k"));
      end if;
      for T in 0 .. K - 1 loop
         if (Interfaces.Shift_Right (Message, T) and 1) = 1 then
            Word := Word xor Row_Of (Masks (T), M);
         end if;
      end loop;
      return (Word, Ok_Status);
   end Rm_Encode;

   --  Reed vote for one monomial: the number of one votes.
   function Votes (W : U64; Mask, M : U32) return Natural;
   function Votes (W : U64; Mask, M : U32) return Natural is
      Ones : Natural := 0;
      Vote : U64;
      Sub  : U32;
   begin
      for Base in U32 range 0 .. 2**Natural (M) - 1 loop
         if (Base and Mask) = 0 then
            Vote := 0;
            Sub := Mask;
            loop
               Vote :=
                 Vote
                 xor (Interfaces.Shift_Right (W, Natural (Base or Sub)) and 1);
               exit when Sub = 0;
               Sub := (Sub - 1) and Mask;
            end loop;
            Ones := Ones + Natural (Vote);
         end if;
      end loop;
      return Ones;
   end Votes;

   function Rm_Decode (R, M : U32; Word : U64) return Decode_Result is
      E       : constant Error := Check_Rm (R, M);
      Masks   : Mask_Array;
      K       : Natural;
      W       : U64 := Word;
      Message : U64 := 0;
      Last    : Natural;
      Start   : Natural;
      Adjust  : U64;
      Total   : Natural;
      Ones    : Natural;
      Coded   : Word_Result;
   begin
      if E.Kind /= Ok then
         return (Value => <>, Status => E);
      end if;
      if M < 6 and then Interfaces.Shift_Right (Word, 2**Natural (M)) /= 0
      then
         return
           (Value  => <>,
            Status => Invalid ("word", "must be below 2^(2^m)"));
      end if;
      Monomials (R, M, Masks, K);
      Last := K;
      for S in reverse 0 .. R loop
         Start := Last;
         while Start > 0
           and then U32 (Count_Ones (U64 (Masks (Start - 1)))) = S
         loop
            Start := Start - 1;
         end loop;
         Adjust := 0;
         Total := 2**Natural (M - S);
         for T in Start .. Last - 1 loop
            Ones := Votes (W, Masks (T), M);
            if Ones * 2 = Total then
               return (Value => <>, Status => (Kind => Decoding_Failure));
            elsif Ones * 2 > Total then
               Message := Message or Interfaces.Shift_Left (1, T);
               Adjust := Adjust xor Row_Of (Masks (T), M);
            end if;
         end loop;
         W := W xor Adjust;
         Last := Start;
      end loop;
      Coded := Rm_Encode (R, M, Message);
      if Coded.Status.Kind /= Ok then
         return (Value => <>, Status => Coded.Status);
      end if;
      return
        ((Coded.Value, Message, U32 (Count_Ones (Coded.Value xor Word))),
         Ok_Status);
   end Rm_Decode;

   --  Fast Hadamard transform of Scores (first 2**m entries), then the best
   --  affine function: larger score first, then the smaller codeword.
   function Decode_Transform
     (M : U32; Word : U64; Scores : in out Score_Array) return Decode_Result;
   function Decode_Transform
     (M : U32; Word : U64; Scores : in out Score_Array) return Decode_Result
   is
      N          : constant Natural := 2**Natural (M);
      Mask       : constant U64 :=
        (if M = 6 then U64'Last else Interfaces.Shift_Left (1, N) - 1);
      Best       : Binary_Decoded := (U64'Last, 0, 0);
      Best_Score : Long_Long_Integer := Long_Long_Integer'First;
      Linear     : U64;
      Candidate  : U64;
      Value      : Long_Long_Integer;
      X, Y       : Long_Long_Integer;
      Half       : Natural;
   begin
      --  Scores stay below 2**26 in size, so the Rust Overflow cannot occur.
      for Pass in 0 .. Natural (M) - 1 loop
         Half := 2**Pass;
         for Chunk in 0 .. N / (2 * Half) - 1 loop
            for I in 0 .. Half - 1 loop
               X := Scores (Chunk * 2 * Half + I);
               Y := Scores (Chunk * 2 * Half + Half + I);
               Scores (Chunk * 2 * Half + I) := X + Y;
               Scores (Chunk * 2 * Half + Half + I) := X - Y;
            end loop;
         end loop;
      end loop;
      for U in 0 .. N - 1 loop
         Linear := 0;
         for I in 0 .. Natural (M) - 1 loop
            if (Interfaces.Shift_Right (U64 (U), I) and 1) = 1 then
               Linear :=
                 Linear xor Row_Of (Interfaces.Shift_Left (U32'(1), I), M);
            end if;
         end loop;
         for Constant_Bit in U64 range 0 .. 1 loop
            Candidate :=
              (if Constant_Bit = 0 then Linear else Linear xor Mask);
            Value := (if Constant_Bit = 0 then Scores (U) else -Scores (U));
            if Value > Best_Score
              or else (Value = Best_Score and then Candidate < Best.Codeword)
            then
               Best_Score := Value;
               Best.Codeword := Candidate;
               Best.Message :=
                 Interfaces.Shift_Left (U64 (U), 1) or Constant_Bit;
            end if;
         end loop;
      end loop;
      Best.Errors := U32 (Count_Ones (Best.Codeword xor Word));
      return (Best, Ok_Status);
   end Decode_Transform;

   function Rm1_Decode_Ml (M : U32; Word : U64) return Decode_Result is
      E      : constant Error := Check_Rm (1, M);
      Scores : Score_Array := [others => 0];
   begin
      if E.Kind /= Ok then
         return (Value => <>, Status => E);
      end if;
      if M < 6 and then Interfaces.Shift_Right (Word, 2**Natural (M)) /= 0
      then
         return
           (Value  => <>,
            Status => Invalid ("word", "must be below 2^(2^m)"));
      end if;
      for J in 0 .. 2**Natural (M) - 1 loop
         Scores (J) :=
           (if (Interfaces.Shift_Right (Word, J) and 1) = 0 then 1 else -1);
      end loop;
      return Decode_Transform (M, Word, Scores);
   end Rm1_Decode_Ml;

   function Rm1_Decode_Soft (M : U32; Soft : Soft_Vector) return Decode_Result
   is
      E      : constant Error := Check_Rm (1, M);
      Scores : Score_Array := [others => 0];
      Word   : U64 := 0;
      Limit  : constant Interfaces.Integer_32 := 2**20;
   begin
      if E.Kind /= Ok then
         return (Value => <>, Status => E);
      end if;
      if Soft'Length /= 2**Natural (M)
        or else (for some X of Soft => X < -Limit or else X > Limit)
      then
         return
           (Value  => <>,
            Status =>
              Invalid
              ("soft", "must have length 2^m and magnitude at most 2^20"));
      end if;
      for J in 0 .. Soft'Length - 1 loop
         Scores (J) := Long_Long_Integer (Soft (Soft'First + J));
         if Soft (Soft'First + J) < 0 then
            Word := Word or Interfaces.Shift_Left (1, J);
         end if;
      end loop;
      return Decode_Transform (M, Word, Scores);
   end Rm1_Decode_Soft;
end Ricemath_Finite_Fields_Codes.Reed_Muller;
