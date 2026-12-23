module Main where

data Proxy a = Proxy

class Super a

class Super (Proxy First) <= Superclass a where
  superclass :: a

data First a = First (forall b. Superclass b => b)

class Member a where
  member :: a -> Proxy Second

data Second a = Second (forall b. Member b => b)
