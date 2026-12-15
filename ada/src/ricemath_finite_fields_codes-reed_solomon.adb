with Ricemath_Finite_Fields_Codes.Field;

package body Ricemath_Finite_Fields_Codes.Reed_Solomon
  with SPARK_Mode => Off
is
   use type U32;
   use type U64;

   Ok_Status : constant Error := (Kind => Ok);
   Zero_Buf  : constant Buf := [others => 0];

   function Check_Code (F : Fp; N, K : Natural; Alpha : U32) return Error is
      O : Field.Order_Result;
   begin
      if N not in 2 .. Max_Degree then
         return Invalid ("n", "must be in 2..=64");
      elsif K not in 1 .. N - 1 then
         return Invalid ("k", "must be in 1..n");
      elsif Alpha mod F.P = 0 then
         return Invalid ("alpha", "must not be 0 mod p");
      end if;
      O := Field.Order (F, Alpha);
      if O.Status.Kind /= Ok then
         return O.Status;
      elsif O.Value /= U64 (N) then
         return Invalid ("alpha", "must have multiplicative order exactly n");
      end if;
      return Ok_Status;
   end Check_Code;

   --  The generator as a stack polynomial; the inputs are already checked.
   procedure Generator_Buf
     (F : Fp; N, K : Natural; Alpha : U32; G : out Buf; Status : out Error);
   procedure Generator_Buf
     (F : Fp; N, K : Natural; Alpha : U32; G : out Buf; Status : out Error)
   is
      Factor : Buf;
      Next   : Buf;
      Len    : Natural;
   begin
      G := Zero_Buf;
      G (0) := 1;
      Status := Ok_Status;
      for I in 1 .. N - K loop
         Factor := Zero_Buf;
         Factor (0) := Field.Neg (F, Field.Pow (F, Alpha, U64 (I)));
         Factor (1) := 1;
         Poly.Mul (F, G, Factor, Next, Len, Status);
         if Status.Kind /= Ok then
            return;
         end if;
         G := Next;
      end loop;
   end Generator_Buf;

   --  The symbols of S: exactly Len, each below p.
   function Check_Symbols
     (Name : String; F : Fp; S : Poly.Vector; Len : Natural) return Error;
   function Check_Symbols
     (Name : String; F : Fp; S : Poly.Vector; Len : Natural) return Error is
   begin
      if S'Length /= Len then
         return Invalid (Name, "wrong number of symbols");
      elsif (for some X of S => X >= F.P) then
         return Invalid (Name, "symbol not below p");
      end if;
      return Ok_Status;
   end Check_Symbols;

   procedure Rs_Generator
     (F      : Fp;
      N, K   : Natural;
      Alpha  : U32;
      Output : in out Poly.Vector;
      Len    : out Natural;
      Status : out Error)
   is
      G : Buf;
   begin
      Len := 0;
      Status := Check_Code (F, N, K, Alpha);
      if Status.Kind /= Ok then
         return;
      elsif Output'Length < N - K + 1 then
         Status :=
           Buffer_Too_Small_Error
             ("out", Ricemath_Finite_Fields_Codes.Count (N - K + 1));
         return;
      end if;
      Generator_Buf (F, N, K, Alpha, G, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for I in Output'Range loop
         Output (I) :=
           (if I - Output'First <= N - K then G (I - Output'First) else 0);
      end loop;
      Len := N - K + 1;
   end Rs_Generator;

   procedure Rs_Encode
     (F       : Fp;
      N, K    : Natural;
      Alpha   : U32;
      Message : Poly.Vector;
      Output  : in out Poly.Vector;
      Status  : out Error)
   is
      G, Shifted, Q, R, C : Buf;
      NQ, NR, Len         : Natural;
   begin
      Status := Check_Code (F, N, K, Alpha);
      if Status.Kind = Ok then
         Status := Check_Symbols ("message", F, Message, K);
      end if;
      if Status.Kind = Ok and then Output'Length < N then
         Status :=
           Buffer_Too_Small_Error
             ("out", Ricemath_Finite_Fields_Codes.Count (N));
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      Generator_Buf (F, N, K, Alpha, G, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Shifted := Zero_Buf;
      for I in 0 .. K - 1 loop
         Shifted (I + N - K) := Message (Message'First + I);
      end loop;
      Q := Zero_Buf;
      R := Zero_Buf;
      Poly.Div_Rem (F, Shifted, G, Q, R, NQ, NR, Status);
      if Status.Kind /= Ok then
         Status := Invalid ("alpha", "bad");
         return;
      end if;
      Poly.Sub (F, Shifted, R, C, Len, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      for I in Output'Range loop
         Output (I) :=
           (if I - Output'First < N then C (I - Output'First) else 0);
      end loop;
   end Rs_Encode;

   procedure Rs_Syndromes
     (F      : Fp;
      N, K   : Natural;
      Alpha  : U32;
      Word   : Poly.Vector;
      Output : in out Poly.Vector;
      Status : out Error)
   is
      W : Buf := Zero_Buf;
      V : Field.Element_Result;
   begin
      Status := Check_Code (F, N, K, Alpha);
      if Status.Kind = Ok then
         Status := Check_Symbols ("word", F, Word, N);
      end if;
      if Status.Kind = Ok and then Output'Length < N - K then
         Status :=
           Buffer_Too_Small_Error
             ("out", Ricemath_Finite_Fields_Codes.Count (N - K));
      end if;
      if Status.Kind /= Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         W (I) := Word (Word'First + I);
      end loop;
      Output := [others => 0];
      for J in 1 .. N - K loop
         V := Poly.Eval (F, W, Field.Pow (F, Alpha, U64 (J)));
         if V.Status.Kind /= Ok then
            Status := V.Status;
            return;
         end if;
         Output (Output'First + J - 1) := V.Value;
      end loop;
   end Rs_Syndromes;
end Ricemath_Finite_Fields_Codes.Reed_Solomon;
