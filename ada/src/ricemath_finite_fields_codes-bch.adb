with Ricemath_Finite_Fields_Codes.Field;

package body Ricemath_Finite_Fields_Codes.Bch
  with SPARK_Mode => On
is
   use type U32;
   use type U64;
   function Degree (A : U64) return Natural
   with Post => Degree'Result <= 63;
   function Degree (A : U64) return Natural is
   begin
      for I in reverse 0 .. 63 loop
         if A / 2**I /= 0 then
            return I;
         end if;
      end loop;
      return 0;
   end Degree;
   function Binary_Rem (A, B : U64) return U64
   with Pre => B > 0, Post => Binary_Rem'Result < B;
   function Binary_Rem (A, B : U64) return U64 is
      R : U64 := A;
   begin
      while R /= 0 and then Degree (R) >= Degree (B) loop
         pragma Loop_Variant (Decreases => R);
         R := R xor B * 2**(Degree (R) - Degree (B));
      end loop;
      return R;
   end Binary_Rem;
   function Gf_Mul (A, B, Prim, M : U32) return U32
   with
     Pre  =>
       M in 2 .. 6
       and then Prim / 2**Natural (M) = 1
       and then A < 2**Natural (M)
       and then B < 2**Natural (M),
     Post => Gf_Mul'Result < 2**Natural (M);
   function Gf_Mul (A, B, Prim, M : U32) return U32 is
      X : U32 := A;
      Y : U32 := B;
      R : U32 := 0;
   begin
      while Y /= 0 loop
         pragma Loop_Variant (Decreases => Y);
         if Y mod 2 = 1 then
            R := R xor X;
         end if;
         Y := Y / 2;
         X := X * 2;
         if (X and 2**Natural (M)) /= 0 then
            X := X xor Prim;
         end if;
      end loop;
      return R;
   end Gf_Mul;
   function Product (A, B : U64) return U64
   with Pre => Degree (A) + Degree (B) <= 63;
   function Product (A, B : U64) return U64 is
      X : U64 := A;
      Y : U64 := B;
      R : U64 := 0;
   begin
      while Y /= 0 loop
         pragma Loop_Variant (Decreases => Y);
         if Y mod 2 = 1 then
            R := R xor X;
         end if;
         X := X * 2;
         Y := Y / 2;
      end loop;
      return R;
   end Product;
   function Generator (N, Prim, M, T : U32) return U64
   with
     Pre =>
       M in 2 .. 6
       and then N = 2**Natural (M) - 1
       and then Prim / 2**Natural (M) = 1
       and then T in 1 .. (N - 1) / 2;
   function Generator (N, Prim, M, T : U32) return U64 is
      Used                   : U64 := 0;
      G                      : U64 := 1;
      Beta, J, Previous, Old : U32;
      C                      : array (0 .. 6) of U32;
      D                      : Natural;
      Minimal                : U64;
   begin
      for E in U32 range 1 .. 2 * T loop
         if (Used and 2**Natural (E)) = 0 then
            Beta := 1;
            for I in 1 .. E loop
               Beta := Gf_Mul (Beta, 2, Prim, M);
            end loop;
            C := [0 => 1, others => 0];
            J := E;
            for Step in 1 .. Natural (M) loop
               Used := Used or 2**Natural (J);
               Previous := 0;
               for I in 0 .. Step loop
                  Old := C (I);
                  C (I) := Gf_Mul (Old, Beta, Prim, M) xor Previous;
                  Previous := Old;
               end loop;
               J := 2 * J mod N;
               Beta := Gf_Mul (Beta, Beta, Prim, M);
               exit when J = E;
            end loop;
            Minimal := 0;
            for I in C'Range loop
               Minimal := Minimal or U64 (C (I)) * 2**I;
            end loop;
            G := Product (G, Minimal);
         end if;
      end loop;
      return G;
   end Generator;
   function Bch_Generator (M, Prim, T : U32) return Word_Result is
      N, Power : U32;
      G        : U64;
   begin
      if M < 2 or else M > 6 then
         return (0, Invalid ("m", "must be in 2..=6"));
      end if;
      N := 2**Natural (M) - 1;
      if Prim / 2**Natural (M) /= 1 then
         return (0, Invalid ("prim", "must have degree m"));
      end if;
      Power := 1;
      for Order in U32 range 1 .. N loop
         Power := Gf_Mul (Power, 2, Prim, M);
         if (Power = 1 and then Order /= N)
           or else (Order = N and then Power /= 1)
         then
            return (0, Invalid ("prim", "x must have order 2^m - 1"));
         end if;
      end loop;
      if T = 0 or else T > (N - 1) / 2 then
         return
           (0,
            Invalid ("t", "must be positive with generator degree below n"));
      end if;
      G := Generator (N, Prim, M, T);
      if Degree (G) >= Natural (N) then
         return (0, Invalid ("t", "generator degree must be below n"));
      end if;
      return (G, (Kind => Ok));
   end Bch_Generator;
   function Bch_Dimension (M, Prim, T : U32) return Word_Result is
      R : Word_Result := Bch_Generator (M, Prim, T);
   begin
      if R.Status.Kind = Ok then
         R.Value := 2**Natural (M) - 1 - U64 (Degree (R.Value));
      end if;
      return R;
   end Bch_Dimension;
   function Encode (N : U32; G, Message : U64) return Word_Result
   with Pre => N in 2 .. 63 and then G >= 2 and then Degree (G) < Natural (N);
   function Encode (N : U32; G, Message : U64) return Word_Result is
      D       : constant Natural := Degree (G);
      Shifted : U64;
   begin
      if Message >= 2**(Natural (N) - D) then
         return (0, Invalid ("message", "must be below 2^k"));
      end if;
      Shifted := Message * 2**D;
      return (Shifted xor Binary_Rem (Shifted, G), (Kind => Ok));
   end Encode;
   function Bch_Encode (M, Prim, T : U32; Message : U64) return Word_Result is
      G : constant Word_Result := Bch_Generator (M, Prim, T);
   begin
      return
        (if G.Status.Kind /= Ok
         then G
         else Encode (2**Natural (M) - 1, G.Value, Message));
   end Bch_Encode;
   procedure Bch_Syndromes
     (M, Prim, T : U32;
      Word       : U64;
      Output     : in out Poly.Vector;
      Status     : out Error)
   is
      G    : constant Word_Result := Bch_Generator (M, Prim, T);
      N    : Natural;
      Beta : U32 := 1;
   begin
      Status := G.Status;
      if Status.Kind /= Ok then
         return;
      end if;
      N := 2**Natural (M) - 1;
      if Word >= 2**N then
         Status := Invalid ("word", "must be below 2^n");
      elsif Output'Length < Natural (2 * T) then
         Status := Buffer_Too_Small_Error ("out", Count (2 * T));
      else
         Output := [others => 0];
         for J in Output'First .. Output'First + (Integer (2 * T) - 1) loop
            Beta := Gf_Mul (Beta, 2, Prim, M);
            for I in reverse 0 .. N - 1 loop
               Output (J) :=
                 Gf_Mul (Output (J), Beta, Prim, M)
                 xor U32 (Word / 2**I mod 2);
            end loop;
         end loop;
      end if;
   end Bch_Syndromes;
   function Qr_Generators (N : U32) return Pair_Result is
      Squares, First, Second : U64 := 0;
      Nonsquares, A, B, R    : U64;
      Found                  : Natural := 0;
   begin
      if N < 7
        or else N > 63
        or else (N mod 8 /= 1 and then N mod 8 /= 7)
        or else not Field.Is_Prime (N)
      then
         return
           (0,
            0,
            Invalid
              ("n",
               "must be prime in 7..=63 and congruent to 1 or 7 modulo 8"));
      end if;
      for I in U32 range 1 .. N - 1 loop
         Squares := Squares or 2**Natural (I * I mod N);
      end loop;
      Nonsquares := (2**Natural (N) - 2) xor Squares;
      for I in 0 .. 3 loop
         A := 2**Natural (N) or 1;
         B := (if I < 2 then Squares else Nonsquares) xor U64 (I mod 2);
         while B /= 0 loop
            pragma Loop_Variant (Decreases => B);
            R := Binary_Rem (A, B);
            A := B;
            B := R;
         end loop;
         if Degree (A) = Natural ((N - 1) / 2) then
            First := Second;
            Second := A;
            Found := Found + 1;
         end if;
      end loop;
      return
        (if Found /= 2
         then (0, 0, No_Value_Error ("expected two QR generators"))
         else
           (U64'Min (First, Second), U64'Max (First, Second), (Kind => Ok)));
   end Qr_Generators;
   function Cyclic_Encode (N : U32; G, Message : U64) return Word_Result is
   begin
      if N < 2 or else N > 63 then
         return (0, Invalid ("n", "must be in 2..=63"));
      elsif G < 2
        or else Degree (G) >= Natural (N)
        or else Binary_Rem (2**Natural (N) or 1, G) /= 0
      then
         return
           (0, Invalid ("g", "must have degree in 1..n and divide x^n + 1"));
      end if;
      return Encode (N, G, Message);
   end Cyclic_Encode;
end Ricemath_Finite_Fields_Codes.Bch;
