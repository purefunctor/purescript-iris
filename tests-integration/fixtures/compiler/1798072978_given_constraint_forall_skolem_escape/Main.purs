module Main where

data Proxy a = Proxy

class Determines a b | a -> b

result :: forall a b. Determines a (forall c. c -> b) => Proxy a -> Proxy b
result _ = Proxy

value :: forall a b. Determines a (forall c. c -> b) => Proxy a -> b
value proxy = value proxy

whole :: forall a b. Determines a b => Proxy a -> Proxy b
whole _ = Proxy

solved :: Determines (forall a. a -> a) (forall c. c -> Int) => Proxy Int
solved = result (Proxy :: Proxy (forall b. b -> b))

solvedWhole :: Determines (forall a. a -> a) (forall c. c -> c) => Proxy (forall d. d -> d)
solvedWhole = whole (Proxy :: Proxy (forall b. b -> b))

escapingResult :: Determines (forall a. a -> a) (forall c. c -> c) => Int
escapingResult = case result (Proxy :: Proxy (forall b. b -> b)) of
  _ -> 0

escapingValue :: Determines (forall a. a -> a) (forall c. c -> c) => Int
escapingValue = case value (Proxy :: Proxy (forall b. b -> b)) of
  _ -> 0
