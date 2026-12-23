module Main where

import Prim.Symbol (class Append)

data T :: Symbol -> Type -> Type
data T s a = T

data Pair a b = Pair a b

class Missing a

class Endless a where
  endless :: a -> Int

class Finite a where
  finite :: a -> Int

instance
  ( Missing a
  , Append s "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz" t
  , Endless (T t a)
  ) =>
  Endless (T s a) where
  endless _ = 0

instance Missing a => Finite (T s a) where
  finite _ = 0

endlessOnly :: Int
endlessOnly = endless (T :: T "" Int)

endlessFirst :: Pair Int Int
endlessFirst = Pair (endless (T :: T "" Int)) (finite (T :: T "" Int))

endlessLast :: Pair Int Int
endlessLast = Pair (finite (T :: T "" Int)) (endless (T :: T "" Int))
