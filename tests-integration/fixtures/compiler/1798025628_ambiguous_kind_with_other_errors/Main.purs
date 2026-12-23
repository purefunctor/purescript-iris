module Main where

data Proxy a = Proxy

type First = Proxy Proxy

type Second = forall z. First -> Proxy z

class Super a

class Super Proxy <= Members a where
  first :: forall z. a -> Int
  second :: Proxy Proxy -> a
  unrelated :: Int Int -> a

mismatch :: Int
mismatch = "text"
