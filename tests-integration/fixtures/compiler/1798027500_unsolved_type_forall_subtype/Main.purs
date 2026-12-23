module Main where

useIdentity :: (forall a. a -> a) -> Int
useIdentity f = f 0

identity :: forall a. a -> a
identity x = x

array = [\_ -> 0, useIdentity]

conditional :: Int
conditional = let handler = if true then \_ -> 0 else useIdentity in handler identity

branches size = case size of
  0 -> \_ -> 0
  _ -> useIdentity

equations 0 = \_ -> 0
equations _ = useIdentity

annotated :: Int
annotated = let (handler :: (forall a. a -> a) -> Int) = \_ -> 0 in handler identity

escaping = \f -> useIdentity f
