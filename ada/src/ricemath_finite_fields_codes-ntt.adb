with Ricemath_Finite_Fields_Codes.Field;

package body Ricemath_Finite_Fields_Codes.Ntt
  with SPARK_Mode => Off
is
   use type U32;
   use type U64;

   package Fld renames Ricemath_Finite_Fields_Codes.Field;

   function Is_Power_Of_Two (N : Natural) return Boolean
   is (N > 0 and then (U32 (N) and U32 (N - 1)) = 0);

   function Ntt_Root (F : Fp; N : Natural) return Fld.Element_Result is
   begin
      if not Is_Power_Of_Two (N)
        or else (U64 (F.P) - 1) mod U64 (N) /= 0
      then
         return (0, Invalid
           ("n", "must be a power of two that divides p - 1"));
      end if;
      return (Fld.Pow (F, Fld.Primitive_Root (F),
                       (U64 (F.P) - 1) / U64 (N)), (Kind => Ok));
   end Ntt_Root;

   procedure Check_Data
     (F : Fp; Name : String; Data : Poly.Vector; Status : out Error);

   procedure Check_Root (F : Fp; N : Natural; Root : U32; Status : out Error);

   procedure Transform (F : Fp; Data : in out Poly.Vector; Root : U32);

   procedure Inverse_Run
     (F : Fp; Data : in out Poly.Vector; Root : U32; Status : out Error);

   --  Checks length (a power of two that divides p - 1) and the values.
   procedure Check_Data
     (F : Fp; Name : String; Data : Poly.Vector; Status : out Error) is
   begin
      Status := (Kind => Ok);
      if not Is_Power_Of_Two (Data'Length)
        or else (U64 (F.P) - 1) mod U64 (Data'Length) /= 0
      then
         Status := Invalid (Name, "length must divide p - 1, a power of two");
         return;
      end if;
      for X of Data loop
         if X >= F.P then
            Status := Invalid (Name, "every value must be below the modulus");
            return;
         end if;
      end loop;
   end Check_Data;

   procedure Check_Root (F : Fp; N : Natural; Root : U32; Status : out Error)
   is
   begin
      Status := (Kind => Ok);
      if Root >= F.P then
         Status := Invalid ("root", "must be below the modulus");
      elsif (if N = 1
             then Root /= 1
             else Fld.Pow (F, Root, U64 (N / 2)) /= Fld.Neg (F, 1))
      then
         Status := Invalid ("root", "is not a primitive root of unity");
      end if;
   end Check_Root;

   procedure Transform (F : Fp; Data : in out Poly.Vector; Root : U32) is
      N     : constant Natural := Data'Length;
      First : constant Natural := Data'First;
      J     : U32 := 0;
      Size  : Natural := 2;
   begin
      for I in 1 .. N - 1 loop
         declare
            Bit : U32 := U32 (N / 2);
         begin
            while (J and Bit) /= 0 loop
               J := J xor Bit;
               Bit := Bit / 2;
            end loop;
            J := J xor Bit;
         end;
         if I < Natural (J) then
            declare
               T : constant U32 := Data (First + I);
            begin
               Data (First + I) := Data (First + Natural (J));
               Data (First + Natural (J)) := T;
            end;
         end if;
      end loop;
      while Size <= N loop
         declare
            W_Len : constant U32 := Fld.Pow (F, Root, U64 (N / Size));
            Half  : constant Natural := Size / 2;
            Start : Natural := 0;
         begin
            while Start < N loop
               declare
                  W : U32 := 1;
               begin
                  for K in 0 .. Half - 1 loop
                     declare
                        Lo : constant Natural := First + Start + K;
                        U  : constant U32 := Data (Lo);
                        V  : constant U32 := Fld.Mul (F, Data (Lo + Half), W);
                     begin
                        Data (Lo) := Fld.Add (F, U, V);
                        Data (Lo + Half) := Fld.Sub (F, U, V);
                        W := Fld.Mul (F, W, W_Len);
                     end;
                  end loop;
               end;
               Start := Start + Size;
            end loop;
         end;
         Size := Size * 2;
      end loop;
   end Transform;

   procedure Inverse_Run
     (F : Fp; Data : in out Poly.Vector; Root : U32; Status : out Error)
   is
      Inverse : constant Fld.Element_Result := Fld.Inv (F, Root);
      Scale   : Fld.Element_Result;
   begin
      Status := (Kind => Ok);
      if Inverse.Status.Kind /= Ok then
         Status := Inverse.Status;
         return;
      end if;
      Transform (F, Data, Inverse.Value);
      Scale := Fld.Inv (F, U32 (Data'Length));
      if Scale.Status.Kind /= Ok then
         Status := Scale.Status;
         return;
      end if;
      for X of Data loop
         X := Fld.Mul (F, X, Scale.Value);
      end loop;
   end Inverse_Run;

   procedure Ntt
     (F : Fp; Data : in out Poly.Vector; Root : U32; Status : out Error) is
   begin
      Check_Data (F, "data", Data, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Check_Root (F, Data'Length, Root, Status);
      if Status.Kind = Ok then
         Transform (F, Data, Root);
      end if;
   end Ntt;

   procedure Intt
     (F : Fp; Data : in out Poly.Vector; Root : U32; Status : out Error) is
   begin
      Check_Data (F, "data", Data, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Check_Root (F, Data'Length, Root, Status);
      if Status.Kind = Ok then
         Inverse_Run (F, Data, Root, Status);
      end if;
   end Intt;

   procedure Convolve_Mod
     (F       : Fp;
      A, B    : Poly.Vector;
      Output  : in out Poly.Vector;
      Scratch : in out Poly.Vector;
      Length  : out Natural;
      Status  : out Error)
   is
      M : Natural;
      N : Natural := 1;
   begin
      Length := 0;
      Status := (Kind => Ok);
      if A'Length = 0 then
         Status := Invalid ("a", "must not be empty");
         return;
      elsif B'Length = 0 then
         Status := Invalid ("b", "must not be empty");
         return;
      end if;
      for X of A loop
         if X >= F.P then
            Status := Invalid ("a", "every value must be below the modulus");
            return;
         end if;
      end loop;
      for X of B loop
         if X >= F.P then
            Status := Invalid ("b", "every value must be below the modulus");
            return;
         end if;
      end loop;
      if A'Length > Natural'Last / 4 or else B'Length > Natural'Last / 4 then
         Status := Overflow_Error ("product length does not fit");
         return;
      end if;
      M := A'Length + B'Length - 1;
      while N < M loop
         N := N * 2;
      end loop;
      if (U64 (F.P) - 1) mod U64 (N) /= 0 then
         Status := Invalid ("n", "transform length must divide p - 1");
         return;
      elsif Output'Length < N then
         Status := Buffer_Too_Small_Error ("out", Count (N));
         return;
      elsif Scratch'Length < N then
         Status := Buffer_Too_Small_Error ("scratch", Count (N));
         return;
      end if;
      declare
         Root : constant U32 :=
           Fld.Pow (F, Fld.Primitive_Root (F), (U64 (F.P) - 1) / U64 (N));
         X    : Poly.Vector (0 .. N - 1) := [others => 0];
         Y    : Poly.Vector (0 .. N - 1) := [others => 0];
      begin
         for I in 0 .. A'Length - 1 loop
            X (I) := A (A'First + I);
         end loop;
         for I in 0 .. B'Length - 1 loop
            Y (I) := B (B'First + I);
         end loop;
         Transform (F, X, Root);
         Transform (F, Y, Root);
         for I in X'Range loop
            X (I) := Fld.Mul (F, X (I), Y (I));
         end loop;
         Inverse_Run (F, X, Root, Status);
         if Status.Kind /= Ok then
            return;
         end if;
         for I in 0 .. N - 1 loop
            Output (Output'First + I) := X (I);
            Scratch (Scratch'First + I) := Y (I);
         end loop;
         Length := M;
      end;
   end Convolve_Mod;

   procedure Convolve_Cyclic_Mod
     (F       : Fp;
      A, B    : Poly.Vector;
      Output  : in out Poly.Vector;
      Scratch : in out Poly.Vector;
      Status  : out Error)
   is
      N : constant Natural := A'Length;
   begin
      Status := (Kind => Ok);
      if not Is_Power_Of_Two (N) or else (U64 (F.P) - 1) mod U64 (N) /= 0 then
         Status := Invalid ("a", "length must divide p - 1, a power of two");
         return;
      elsif B'Length /= N then
         Status := Invalid ("b", "length must equal the length of a");
         return;
      elsif (for some X of A => X >= F.P) then
         Status := Invalid ("a", "every value must be below the modulus");
         return;
      elsif (for some X of B => X >= F.P) then
         Status := Invalid ("b", "every value must be below the modulus");
         return;
      elsif Output'Length < N then
         Status := Buffer_Too_Small_Error ("out", Count (N));
         return;
      elsif Scratch'Length < N then
         Status := Buffer_Too_Small_Error ("scratch", Count (N));
         return;
      end if;
      declare
         Root : constant U32 :=
           Fld.Pow (F, Fld.Primitive_Root (F), (U64 (F.P) - 1) / U64 (N));
         X    : Poly.Vector (0 .. N - 1) := [others => 0];
         Y    : Poly.Vector (0 .. N - 1) := [others => 0];
      begin
         for I in 0 .. N - 1 loop
            X (I) := A (A'First + I);
            Y (I) := B (B'First + I);
         end loop;
         Transform (F, X, Root);
         Transform (F, Y, Root);
         for I in X'Range loop
            X (I) := Fld.Mul (F, X (I), Y (I));
         end loop;
         Inverse_Run (F, X, Root, Status);
         if Status.Kind /= Ok then
            return;
         end if;
         for I in 0 .. N - 1 loop
            Output (Output'First + I) := X (I);
            Scratch (Scratch'First + I) := Y (I);
         end loop;
      end;
   end Convolve_Cyclic_Mod;
end Ricemath_Finite_Fields_Codes.Ntt;
