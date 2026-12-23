module Main where

data Proxy a = Proxy

class Determines a b | a -> b

determined :: forall a b. Determines a b => Proxy a -> Proxy b
determined _ = Proxy

solved :: Determines (forall a. a -> a) Int => Proxy Int
solved = determined (Proxy :: Proxy (forall b. b -> b))

mismatched :: Determines (forall a. a -> a) Int => Proxy String
mismatched = determined (Proxy :: Proxy (forall b. b -> b))

result :: forall a b. Determines a (forall c. c -> b) => Proxy a -> b
result proxy = result proxy

escaping :: Determines Int (forall a. a -> a) => String
escaping = result (Proxy :: Proxy Int)
