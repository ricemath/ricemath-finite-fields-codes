with Interfaces;

package body Ricemath_Finite_Fields_Codes.Hamming
  with SPARK_Mode => Off
is
   use type U32;
   use type U64;

   function Bit (Index : U32) return U64
   is (Interfaces.Shift_Left (U64 (1), Natural (Index)));

   function Mask (Bits : U32) return U64
   is (if Bits = 64 then U64'Last else Bit (Bits) - 1);

   function Valid_R (R : U32) return Boolean
   is (R in 2 .. 6);

   function Bad_R return Error
   is (Invalid ("r", "must be in 2..=6"));

   function Parity (Word : U64) return U64;
   function Parity (Word : U64) return U64 is
      Rest  : U64 := Word;
      Count : U64 := 0;
   begin
      while Rest /= 0 loop
         Count := Count + (Rest and 1);
         Rest := Interfaces.Shift_Right (Rest, 1);
      end loop;
      return Count mod 2;
   end Parity;

   function Syndrome_Of (N : U32; Word : U64) return U32;
   function Syndrome_Of (N : U32; Word : U64) return U32 is
      S : U32 := 0;
   begin
      for Position in 1 .. N loop
         if (Word and Bit (Position - 1)) /= 0 then
            S := S xor Position;
         end if;
      end loop;
      return S;
   end Syndrome_Of;

   function Encode (R : U32; Message : U64) return U64;
   function Encode (R : U32; Message : U64) return U64 is
      N               : constant U32 :=
        Interfaces.Shift_Left (U32 (1), Natural (R)) - 1;
      Word            : U64 := 0;
      Source          : U32 := 0;
      Parity_Position : U32 := 1;
   begin
      for Position in 1 .. N loop
         if (Position and (Position - 1)) /= 0 then
            if (Interfaces.Shift_Right (Message, Natural (Source)) and 1) /= 0
            then
               Word := Word or Bit (Position - 1);
            end if;
            Source := Source + 1;
         end if;
      end loop;
      while Parity_Position <= N loop
         declare
            P : U64 := 0;
         begin
            for Position in 1 .. N loop
               if (Position and Parity_Position) /= 0
                 and then (Word and Bit (Position - 1)) /= 0
               then
                  P := P xor 1;
               end if;
            end loop;
            if P /= 0 then
               Word := Word or Bit (Parity_Position - 1);
            end if;
         end;
         Parity_Position := Parity_Position * 2;
      end loop;
      return Word;
   end Encode;

   function Extract (R : U32; Word : U64) return U64;
   function Extract (R : U32; Word : U64) return U64 is
      N      : constant U32 :=
        Interfaces.Shift_Left (U32 (1), Natural (R)) - 1;
      Result : U64 := 0;
      Target : U32 := 0;
   begin
      for Position in 1 .. N loop
         if (Position and (Position - 1)) /= 0 then
            if (Word and Bit (Position - 1)) /= 0 then
               Result := Result or Bit (Target);
            end if;
            Target := Target + 1;
         end if;
      end loop;
      return Result;
   end Extract;

   function Hamming_Syndrome (R : U32; Word : U64) return Syndrome_Result is
   begin
      if not Valid_R (R) then
         return (0, Bad_R);
      end if;
      declare
         N : constant U32 := Interfaces.Shift_Left (U32 (1), Natural (R)) - 1;
      begin
         if (Word and not Mask (N)) /= 0 then
            return (0, Invalid ("word", "out of range"));
         end if;
         return (Syndrome_Of (N, Word), (Kind => Ok));
      end;
   end Hamming_Syndrome;

   function Extended_Hamming_Encode (R : U32; Message : U64) return Word_Result
   is
   begin
      if not Valid_R (R) then
         return (0, Bad_R);
      end if;
      declare
         N    : constant U32 :=
           Interfaces.Shift_Left (U32 (1), Natural (R)) - 1;
         K    : constant U32 := N - R;
         Word : U64;
      begin
         if Message > Mask (K) then
            return (0, Invalid ("message", "out of range"));
         end if;
         Word := Encode (R, Message);
         return
           (Word or Interfaces.Shift_Left (Parity (Word), Natural (N)),
            (Kind => Ok));
      end;
   end Extended_Hamming_Encode;

   function Extended_Hamming_Decode (R : U32; Word : U64) return Decoded_Result
   is
   begin
      if not Valid_R (R) then
         return (0, 0, 0, Bad_R);
      end if;
      declare
         N     : constant U32 :=
           Interfaces.Shift_Left (U32 (1), Natural (R)) - 1;
         Total : constant U32 := N + 1;
         S     : constant U32 := Syndrome_Of (N, Word and Mask (N));
         Odd   : constant Boolean := Parity (Word) /= 0;
         Fixed : U64 := Word;
      begin
         if (Word and not Mask (Total)) /= 0 then
            return (0, 0, 0, Invalid ("word", "out of range"));
         end if;
         if not Odd and then S /= 0 then
            return (0, 0, 0, (Kind => Decoding_Failure));
         end if;
         if Odd then
            Fixed := Word xor Bit (if S = 0 then N else S - 1);
         end if;
         return
           (Codeword => Fixed,
            Message  => Extract (R, Fixed),
            Errors   => (if Odd then 1 else 0),
            Status   => (Kind => Ok));
      end;
   end Extended_Hamming_Decode;
end Ricemath_Finite_Fields_Codes.Hamming;
