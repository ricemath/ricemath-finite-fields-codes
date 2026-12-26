package body Ricemath_Finite_Fields_Codes.Rs_Gf2m
  with SPARK_Mode => Off
is
   use type U32;
   use type U64;
   use type Symbol;

   Ok_Status : constant Error := (Kind => Ok);

   function Mul_Raw (M : Natural; Poly, A, B : U32) return U32;
   function Mul_Raw (M : Natural; Poly, A, B : U32) return U32 is
      X : U32 := A;
      Y : U32 := B;
      R : U32 := 0;
   begin
      while Y /= 0 loop
         if (Y and 1) = 1 then
            R := R xor X;
         end if;
         Y := Y / 2;
         X := X * 2;
         if (X / 2**M) mod 2 = 1 then
            X := X xor Poly;
         end if;
      end loop;
      return R;
   end Mul_Raw;

   function Pow_Raw (M : Natural; Poly, A : U32; E : U64) return U32;
   function Pow_Raw (M : Natural; Poly, A : U32; E : U64) return U32 is
      Base : U32 := A;
      R    : U32 := 1;
      Rest : U64 := E;
   begin
      while Rest /= 0 loop
         if (Rest and 1) = 1 then
            R := Mul_Raw (M, Poly, R, Base);
         end if;
         Base := Mul_Raw (M, Poly, Base, Base);
         Rest := Rest / 2;
      end loop;
      return R;
   end Pow_Raw;

   function Order (F : Gf2m) return Natural
   is (2**F.M - 1);

   function Mulu (F : Gf2m; A, B : U32) return Symbol
   is (Symbol (Mul_Raw (F.M, F.Polynomial, A, B)));

   function Alpha (F : Gf2m; E : Natural) return U32
   is (Pow_Raw (F.M, F.Polynomial, 2, U64 (E mod Order (F))));

   function New_Gf2m (M : Natural; Polynomial : U32) return Field_Result is
      Bad  : constant Error := Invalid ("polynomial", "x is not primitive");
      Rest : U64;
      Q    : U64 := 2;
      Full : U64;
   begin
      if M not in 2 .. 16 then
         return (Value => <>, Status => Invalid ("m", "must be in 2..=16"));
      end if;
      if Polynomial / 2**M /= 1 or else (Polynomial and 1) = 0 then
         return
           (Value  => <>,
            Status =>
              Invalid
                ("polynomial",
                 "must have bit m set, no higher bit, and constant term 1"));
      end if;
      Full := 2**M - 1;
      if Pow_Raw (M, Polynomial, 2, Full) /= 1 then
         return (Value => <>, Status => Bad);
      end if;
      Rest := Full;
      while Rest > 1 loop
         if Rest mod Q = 0 then
            while Rest mod Q = 0 loop
               Rest := Rest / Q;
            end loop;
            if Pow_Raw (M, Polynomial, 2, Full / Q) = 1 then
               return (Value => <>, Status => Bad);
            end if;
         end if;
         Q := Q + 1;
      end loop;
      return
        (Value => (M => M, Polynomial => Polynomial), Status => Ok_Status);
   end New_Gf2m;

   function Bad_Element (F : Gf2m; Name : String; A : Symbol) return Error
   is (if U32 (A) / 2**F.M /= 0
       then Invalid (Name, "must be below 2^m")
       else Ok_Status);

   function Add (F : Gf2m; A, B : Symbol) return Symbol_Result is
      Ea : constant Error := Bad_Element (F, "a", A);
      Eb : constant Error := Bad_Element (F, "b", B);
   begin
      if Ea.Kind /= Ok then
         return (Value => 0, Status => Ea);
      elsif Eb.Kind /= Ok then
         return (Value => 0, Status => Eb);
      end if;
      return (Value => A xor B, Status => Ok_Status);
   end Add;

   function Mul (F : Gf2m; A, B : Symbol) return Symbol_Result is
      Ea : constant Error := Bad_Element (F, "a", A);
      Eb : constant Error := Bad_Element (F, "b", B);
   begin
      if Ea.Kind /= Ok then
         return (Value => 0, Status => Ea);
      elsif Eb.Kind /= Ok then
         return (Value => 0, Status => Eb);
      end if;
      return (Value => Mulu (F, U32 (A), U32 (B)), Status => Ok_Status);
   end Mul;

   function Pow (F : Gf2m; A : Symbol; E : U64) return Symbol_Result is
      Ea : constant Error := Bad_Element (F, "a", A);
   begin
      if Ea.Kind /= Ok then
         return (Value => 0, Status => Ea);
      end if;
      return
        (Value  => Symbol (Pow_Raw (F.M, F.Polynomial, U32 (A), E)),
         Status => Ok_Status);
   end Pow;

   function Inv (F : Gf2m; A : Symbol) return Symbol_Result is
      Ea : constant Error := Bad_Element (F, "a", A);
   begin
      if Ea.Kind /= Ok then
         return (Value => 0, Status => Ea);
      elsif A = 0 then
         return (Value => 0, Status => (Kind => No_Inverse));
      end if;
      return Pow (F, A, U64 (2**F.M) - 2);
   end Inv;

   procedure Fill_Tables
     (F : Gf2m; Exp, Log : in out Symbol_Vector; Status : out Error)
   is
      N : constant Natural := Order (F);
      V : U32 := 1;
   begin
      if Exp'Length < N then
         Status := Buffer_Too_Small_Error ("exp", Count (N));
         return;
      elsif Log'Length < N + 1 then
         Status := Buffer_Too_Small_Error ("log", Count (N + 1));
         return;
      end if;
      for I in 0 .. N - 1 loop
         Exp (Exp'First + I) := Symbol (V);
         Log (Log'First + Natural (V)) := Symbol (I);
         V := Mul_Raw (F.M, F.Polynomial, V, 2);
      end loop;
      Log (Log'First) := 0;
      Status := Ok_Status;
   end Fill_Tables;

   function Mul_Tables
     (F : Gf2m; Exp, Log : Symbol_Vector; A, B : Symbol) return Symbol_Result
   is
      N  : constant Natural := Order (F);
      Ea : constant Error := Bad_Element (F, "a", A);
      Eb : constant Error := Bad_Element (F, "b", B);
   begin
      if Ea.Kind /= Ok then
         return (Value => 0, Status => Ea);
      elsif Eb.Kind /= Ok then
         return (Value => 0, Status => Eb);
      elsif Exp'Length < N or else Log'Length <= N then
         return
           (Value => 0, Status => Invalid ("exp", "tables are too short"));
      elsif A = 0 or else B = 0 then
         return (Value => 0, Status => Ok_Status);
      end if;
      return
        (Value  =>
           Exp
             (Exp'First
              + (Natural (Log (Log'First + Natural (A)))
                 + Natural (Log (Log'First + Natural (B))))
                mod N),
         Status => Ok_Status);
   end Mul_Tables;

   function Check_Code (F : Gf2m; N, K, First_Root : Natural) return Error
   is (if N not in 2 .. Order (F)
       then Invalid ("n", "must be in 2..=2^m - 1")
       elsif K not in 1 .. N - 1
       then Invalid ("k", "must be in 1..n")
       elsif First_Root >= Order (F)
       then Invalid ("first_root", "must be below 2^m - 1")
       else Ok_Status);

   function Check_Symbols
     (F : Gf2m; Name : String; S : Symbol_Vector) return Error is
   begin
      for X of S loop
         if U32 (X) / 2**F.M /= 0 then
            return Invalid (Name, "symbols must be below 2^m");
         end if;
      end loop;
      return Ok_Status;
   end Check_Symbols;

   function Check_Bytes (F : Gf2m) return Error
   is (if F.M /= 8
       then Invalid ("field", "the byte functions need m = 8")
       else Ok_Status);

   function To_Symbols (B : Byte_Vector) return Symbol_Vector
   is ([for X of B => Symbol (X)]);

   --  g (0 .. Parity), lowest coefficient first.
   function Generator_Of
     (F : Gf2m; Parity, First_Root : Natural) return Symbol_Vector
   is
      G    : Symbol_Vector (0 .. Parity) := [others => 0];
      Root : U32;
      Low  : Symbol;
   begin
      G (0) := 1;
      for I in 0 .. Parity - 1 loop
         Root := Alpha (F, First_Root + I);
         for J in reverse 0 .. I + 1 loop
            Low := (if J = 0 then 0 else G (J - 1));
            G (J) := Low xor Mulu (F, Root, U32 (G (J)));
         end loop;
      end loop;
      return G;
   end Generator_Of;

   procedure Generator
     (F          : Gf2m;
      Parity     : Natural;
      First_Root : Natural;
      Output     : in out Symbol_Vector;
      Length     : out Natural;
      Status     : out Error) is
   begin
      Length := 0;
      if Parity not in 1 .. Order (F) - 1 then
         Status := Invalid ("parity", "must be in 1..2^m - 1");
      elsif First_Root >= Order (F) then
         Status := Invalid ("first_root", "must be below 2^m - 1");
      elsif Output'Length < Parity + 1 then
         Status := Buffer_Too_Small_Error ("out", Count (Parity + 1));
      else
         declare
            G : constant Symbol_Vector := Generator_Of (F, Parity, First_Root);
         begin
            Output := [others => 0];
            for I in G'Range loop
               Output (Output'First + I) := G (I);
            end loop;
            Length := Parity + 1;
            Status := Ok_Status;
         end;
      end if;
   end Generator;

   --  The N symbols of the systematic word, 0-based.
   function Encode_Word
     (F : Gf2m; N, K : Natural; First_Root : Natural; Message : Symbol_Vector)
      return Symbol_Vector
   is
      Parity   : constant Natural := N - K;
      G        : constant Symbol_Vector :=
        Generator_Of (F, Parity, First_Root);
      R        : Symbol_Vector (0 .. Parity - 1) := [others => 0];
      Word     : Symbol_Vector (0 .. N - 1) := [others => 0];
      Feedback : U32;
      Low      : Symbol;
   begin
      for I in reverse 0 .. K - 1 loop
         Feedback := U32 (Message (Message'First + I) xor R (Parity - 1));
         for J in reverse 0 .. Parity - 1 loop
            Low := (if J = 0 then 0 else R (J - 1));
            R (J) := Low xor Mulu (F, Feedback, U32 (G (J)));
         end loop;
      end loop;
      for I in 0 .. Parity - 1 loop
         Word (I) := R (I);
      end loop;
      for I in 0 .. K - 1 loop
         Word (Parity + I) := Message (Message'First + I);
      end loop;
      return Word;
   end Encode_Word;

   procedure Encode
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Message    : Symbol_Vector;
      Output     : in out Symbol_Vector;
      Status     : out Error)
   is
      Code : constant Error := Check_Code (F, N, K, First_Root);
   begin
      if Code.Kind /= Ok then
         Status := Code;
      elsif Message'Length /= K then
         Status := Invalid ("message", "must have exactly k symbols");
      elsif Check_Symbols (F, "message", Message).Kind /= Ok then
         Status := Check_Symbols (F, "message", Message);
      elsif Output'Length < N then
         Status := Buffer_Too_Small_Error ("out", Count (N));
      else
         declare
            W : constant Symbol_Vector :=
              Encode_Word (F, N, K, First_Root, Message);
         begin
            Output := [others => 0];
            for I in W'Range loop
               Output (Output'First + I) := W (I);
            end loop;
            Status := Ok_Status;
         end;
      end if;
   end Encode;

   procedure Encode_Bytes
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Message    : Byte_Vector;
      Output     : in out Byte_Vector;
      Status     : out Error)
   is
      Bytes : constant Error := Check_Bytes (F);
      Code  : constant Error :=
        (if Bytes.Kind /= Ok then Bytes else Check_Code (F, N, K, First_Root));
   begin
      if Code.Kind /= Ok then
         Status := Code;
      elsif Message'Length /= K then
         Status := Invalid ("message", "must have exactly k symbols");
      elsif Output'Length < N then
         Status := Buffer_Too_Small_Error ("out", Count (N));
      else
         declare
            W : constant Symbol_Vector :=
              Encode_Word (F, N, K, First_Root, To_Symbols (Message));
         begin
            Output := [others => 0];
            for I in W'Range loop
               Output (Output'First + I) := Byte (W (I));
            end loop;
            Status := Ok_Status;
         end;
      end if;
   end Encode_Bytes;

   --  The N-K syndromes of a 0-based word.
   function Syndromes_Of
     (F          : Gf2m;
      N          : Natural;
      First_Root : Natural;
      Parity     : Natural;
      Word       : Symbol_Vector) return Symbol_Vector
   is
      S   : Symbol_Vector (0 .. Parity - 1) := [others => 0];
      X   : U32;
      Acc : Symbol;
   begin
      for I in S'Range loop
         X := Alpha (F, First_Root + I);
         Acc := 0;
         for J in reverse 0 .. N - 1 loop
            Acc := Mulu (F, U32 (Acc), X) xor Word (Word'First + J);
         end loop;
         S (I) := Acc;
      end loop;
      return S;
   end Syndromes_Of;

   procedure Syndromes_Core
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Output     : in out Symbol_Vector;
      Status     : out Error) is
   begin
      if Word'Length /= N then
         Status := Invalid ("word", "must have exactly n symbols");
      elsif Output'Length < N - K then
         Status := Buffer_Too_Small_Error ("out", Count (N - K));
      else
         declare
            S : constant Symbol_Vector :=
              Syndromes_Of (F, N, First_Root, N - K, Word);
         begin
            Output := [others => 0];
            for I in S'Range loop
               Output (Output'First + I) := S (I);
            end loop;
            Status := Ok_Status;
         end;
      end if;
   end Syndromes_Core;

   procedure Syndromes
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Output     : in out Symbol_Vector;
      Status     : out Error)
   is
      Code : constant Error := Check_Code (F, N, K, First_Root);
   begin
      if Code.Kind /= Ok then
         Status := Code;
      elsif Word'Length /= N then
         Status := Invalid ("word", "must have exactly n symbols");
      elsif Check_Symbols (F, "word", Word).Kind /= Ok then
         Status := Check_Symbols (F, "word", Word);
      else
         Syndromes_Core (F, N, K, First_Root, Word, Output, Status);
      end if;
   end Syndromes;

   procedure Syndromes_Bytes
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Byte_Vector;
      Output     : in out Symbol_Vector;
      Status     : out Error)
   is
      Bytes : constant Error := Check_Bytes (F);
      Code  : constant Error :=
        (if Bytes.Kind /= Ok then Bytes else Check_Code (F, N, K, First_Root));
   begin
      if Code.Kind /= Ok then
         Status := Code;
      else
         Syndromes_Core
           (F, N, K, First_Root, To_Symbols (Word), Output, Status);
      end if;
   end Syndromes_Bytes;

   function Eval (F : Gf2m; P : Symbol_Vector; X : U32) return Symbol is
      Acc : Symbol := 0;
   begin
      for I in reverse P'Range loop
         Acc := Mulu (F, U32 (Acc), X) xor P (I);
      end loop;
      return Acc;
   end Eval;

   function Check_Erasures
     (N, Parity : Natural; Erasures : Position_Vector) return Error is
   begin
      if Erasures'Length > Parity then
         return Invalid ("erasures", "at most n - k places, each below n");
      end if;
      for I in Erasures'Range loop
         if Erasures (I) >= N then
            return Invalid ("erasures", "at most n - k places, each below n");
         end if;
         for J in I + 1 .. Erasures'Last loop
            if Erasures (J) = Erasures (I) then
               return Invalid ("erasures", "places must be distinct");
            end if;
         end loop;
      end loop;
      return Ok_Status;
   end Check_Erasures;

   --  Erasure locator, then Berlekamp-Massey seeded with it. Lam enters
   --  as zero and leaves as the error locator of degree Length.
   procedure Seeded_Berlekamp_Massey
     (F        : Gf2m;
      Parity   : Natural;
      Erasures : Position_Vector;
      S        : Symbol_Vector;
      Lam      : in out Symbol_Vector;
      Length   : out Natural);

   procedure Seeded_Berlekamp_Massey
     (F        : Gf2m;
      Parity   : Natural;
      Erasures : Position_Vector;
      S        : Symbol_Vector;
      Lam      : in out Symbol_Vector;
      Length   : out Natural)
   is
      Size   : constant Natural := Parity + 1;
      Erased : constant Natural := Erasures'Length;
      Prev   : Symbol_Vector (0 .. Size - 1);
      Tmp    : Symbol_Vector (0 .. Size - 1);
      Shift  : Natural := 1;
      Last   : Symbol := 1;
      D      : Symbol;
      Scale  : U32;
      X      : U32;
      Inv_L  : Symbol_Result;
   begin
      Lam (0) := 1;
      for Fi in 0 .. Erased - 1 loop
         X := Alpha (F, Erasures (Erasures'First + Fi));
         for J in reverse 1 .. Fi + 1 loop
            Lam (J) := Lam (J) xor Mulu (F, X, U32 (Lam (J - 1)));
         end loop;
      end loop;
      Prev := Lam;
      Length := Erased;
      for I in Erased .. Parity - 1 loop
         D := S (I);
         for J in 1 .. Length loop
            D := D xor Mulu (F, U32 (Lam (J)), U32 (S (I - J)));
         end loop;
         if D = 0 then
            Shift := Shift + 1;
         else
            Tmp := Lam;
            Inv_L := Inv (F, Last);
            Scale := U32 (Mulu (F, U32 (D), U32 (Inv_L.Value)));
            for J in 0 .. Size - 1 loop
               if J + Shift < Size then
                  Lam (J + Shift) :=
                    Lam (J + Shift) xor Mulu (F, Scale, U32 (Prev (J)));
               end if;
            end loop;
            if 2 * Length <= I + Erased then
               Length := I + 1 + Erased - Length;
               Prev := Tmp;
               Last := D;
               Shift := 1;
            else
               Shift := Shift + 1;
            end if;
         end if;
      end loop;
   end Seeded_Berlekamp_Massey;

   --  Omega = S Lambda mod x^parity, and the derivative of Lambda.
   procedure Omega_And_Derivative
     (F      : Gf2m;
      Parity : Natural;
      Length : Natural;
      S      : Symbol_Vector;
      Lam    : Symbol_Vector;
      Omega  : in out Symbol_Vector;
      Deriv  : in out Symbol_Vector);

   procedure Omega_And_Derivative
     (F      : Gf2m;
      Parity : Natural;
      Length : Natural;
      S      : Symbol_Vector;
      Lam    : Symbol_Vector;
      Omega  : in out Symbol_Vector;
      Deriv  : in out Symbol_Vector)
   is
      Size : constant Natural := Parity + 1;
      Acc  : Symbol;
   begin
      for I in 0 .. Parity - 1 loop
         Acc := 0;
         for J in 0 .. Natural'Min (I, Length) loop
            Acc := Acc xor Mulu (F, U32 (Lam (J)), U32 (S (I - J)));
         end loop;
         Omega (I) := Acc;
      end loop;
      for J in 0 .. Size - 2 loop
         if J mod 2 = 0 then
            Deriv (J) := Lam (J + 1);
         end if;
      end loop;
   end Omega_And_Derivative;

   --  Decoding of a 0-based word. Pos (0 .. Count - 1) and Val hold the
   --  corrections; Count is 0 for a code word.
   procedure Decode_Core
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Erasures   : Position_Vector;
      Pos, Val   : out Symbol_Vector;
      Count      : out Natural;
      Status     : out Error)
   is
      Parity  : constant Natural := N - K;
      Size    : constant Natural := Parity + 1;
      S       : Symbol_Vector (0 .. Size - 1) := [others => 0];
      Lam     : Symbol_Vector (0 .. Size - 1) := [others => 0];
      Omega   : Symbol_Vector (0 .. Parity - 1) := [others => 0];
      Deriv   : Symbol_Vector (0 .. Size - 1) := [others => 0];
      Erased  : constant Natural := Erasures'Length;
      Length  : Natural;
      Acc     : Symbol;
      X       : U32;
      Inv_X   : U32;
      Order_N : constant Natural := Order (F);
      Expo    : U64;
      Den     : Symbol_Result;
      Ratio   : Symbol;
      Clean   : Boolean := True;
      Term    : Symbol_Vector (0 .. Size - 1) := [others => 0];
      Inv_L   : Symbol_Result;
      Fail    : constant Error := (Kind => Decoding_Failure);
   begin
      Pos := [others => 0];
      Val := [others => 0];
      Count := 0;
      declare
         Syn : constant Symbol_Vector :=
           Syndromes_Of (F, N, First_Root, Parity, Word);
      begin
         for I in Syn'Range loop
            S (I) := Syn (I);
            Clean := Clean and then Syn (I) = 0;
         end loop;
      end;
      Status := Ok_Status;
      if Clean then
         return;
      end if;
      Seeded_Berlekamp_Massey (F, Parity, Erasures, S, Lam, Length);
      if 2 * Length > Parity + Erased
        or else Length >= Size
        or else Lam (Length) = 0
      then
         Status := Fail;
         return;
      end if;
      for J in Length + 1 .. Size - 1 loop
         if Lam (J) /= 0 then
            Status := Fail;
            return;
         end if;
      end loop;
      Omega_And_Derivative (F, Parity, Length, S, Lam, Omega, Deriv);
      Expo := U64 ((Order_N + 1 - First_Root mod Order_N) mod Order_N);
      for I in 0 .. N - 1 loop
         Inv_X := Alpha (F, (Order_N - I mod Order_N) mod Order_N);
         if Eval (F, Lam, Inv_X) = 0 then
            if Count >= Length then
               Status := Fail;
               return;
            end if;
            Den := (Value => Eval (F, Deriv, Inv_X), Status => Ok_Status);
            if Den.Value = 0 then
               Status := Fail;
               return;
            end if;
            Den := Inv (F, Den.Value);
            Ratio := Mulu (F, U32 (Eval (F, Omega, Inv_X)), U32 (Den.Value));
            X := Alpha (F, I);
            Pos (Count) := Symbol (I);
            Val (Count) :=
              Mulu (F, Pow_Raw (F.M, F.Polynomial, X, Expo), U32 (Ratio));
            Count := Count + 1;
         end if;
      end loop;
      if Count /= Length then
         Status := Fail;
         return;
      end if;
      --  The corrected word must have all syndromes 0.
      for J in 0 .. Count - 1 loop
         X := Alpha (F, Natural (Pos (J)));
         Term (J) :=
           Mulu
             (F,
              Pow_Raw (F.M, F.Polynomial, X, U64 (First_Root)),
              U32 (Val (J)));
      end loop;
      for I in 0 .. Parity - 1 loop
         Acc := S (I);
         for J in 0 .. Count - 1 loop
            Acc := Acc xor Term (J);
            Term (J) := Mulu (F, Alpha (F, Natural (Pos (J))), U32 (Term (J)));
         end loop;
         if Acc /= 0 then
            Status := Fail;
            return;
         end if;
      end loop;
   end Decode_Core;

   procedure Decode_Common
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Erasures   : Position_Vector;
      Result     : out Symbol_Vector;
      Changed    : out Natural;
      Status     : out Error)
   is
      Pos   : Symbol_Vector (0 .. N - K);
      Val   : Symbol_Vector (0 .. N - K);
      Count : Natural;
   begin
      Result := Word;
      Changed := 0;
      Decode_Core
        (F, N, K, First_Root, Word, Erasures, Pos, Val, Count, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for J in 0 .. Count - 1 loop
         if Val (J) /= 0 then
            Changed := Changed + 1;
         end if;
         Result (Result'First + Natural (Pos (J))) :=
           Word (Word'First + Natural (Pos (J))) xor Val (J);
      end loop;
   end Decode_Common;

   procedure Decode
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Symbol_Vector;
      Erasures   : Position_Vector;
      Output     : in out Symbol_Vector;
      Changed    : out Natural;
      Status     : out Error)
   is
      Code : constant Error := Check_Code (F, N, K, First_Root);
      Syms : Error;
      Eras : Error;
   begin
      Changed := 0;
      if Code.Kind /= Ok then
         Status := Code;
         return;
      elsif Word'Length /= N then
         Status := Invalid ("word", "must have exactly n symbols");
         return;
      end if;
      Syms := Check_Symbols (F, "word", Word);
      Eras := Check_Erasures (N, N - K, Erasures);
      if Syms.Kind /= Ok then
         Status := Syms;
      elsif Eras.Kind /= Ok then
         Status := Eras;
      elsif Output'Length < N then
         Status := Buffer_Too_Small_Error ("out", Count (N));
      else
         declare
            Fixed : Symbol_Vector (0 .. N - 1);
         begin
            Decode_Common
              (F, N, K, First_Root, Word, Erasures, Fixed, Changed, Status);
            if Status.Kind = Ok then
               Output := [others => 0];
               for I in Fixed'Range loop
                  Output (Output'First + I) := Fixed (I);
               end loop;
            end if;
         end;
      end if;
   end Decode;

   procedure Decode_Bytes
     (F          : Gf2m;
      N, K       : Natural;
      First_Root : Natural;
      Word       : Byte_Vector;
      Erasures   : Position_Vector;
      Output     : in out Byte_Vector;
      Changed    : out Natural;
      Status     : out Error)
   is
      Bytes : constant Error := Check_Bytes (F);
      Code  : constant Error :=
        (if Bytes.Kind /= Ok then Bytes else Check_Code (F, N, K, First_Root));
      Eras  : Error;
   begin
      Changed := 0;
      if Code.Kind /= Ok then
         Status := Code;
         return;
      elsif Word'Length /= N then
         Status := Invalid ("word", "must have exactly n symbols");
         return;
      end if;
      Eras := Check_Erasures (N, N - K, Erasures);
      if Eras.Kind /= Ok then
         Status := Eras;
      elsif Output'Length < N then
         Status := Buffer_Too_Small_Error ("out", Count (N));
      else
         declare
            Fixed : Symbol_Vector (0 .. N - 1);
         begin
            Decode_Common
              (F,
               N,
               K,
               First_Root,
               To_Symbols (Word),
               Erasures,
               Fixed,
               Changed,
               Status);
            if Status.Kind = Ok then
               Output := [others => 0];
               for I in Fixed'Range loop
                  Output (Output'First + I) := Byte (Fixed (I));
               end loop;
            end if;
         end;
      end if;
   end Decode_Bytes;
end Ricemath_Finite_Fields_Codes.Rs_Gf2m;
