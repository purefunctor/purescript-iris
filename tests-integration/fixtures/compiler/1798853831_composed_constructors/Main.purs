module Main (Packet(..), single, many, delayed, reversed, shared, loop) where

import Prelude

data Packet = Packet String (Array Int)

class Payload a where
  payload :: a -> Array Int

instance Payload Int where
  payload = pure

encode :: forall a. Payload a => a -> Packet
encode = Packet "single" <<< payload

single :: (Int -> Int) -> Packet
single read = encode (read 4)

many :: Array Int -> Packet
many = identity >>> Packet "many"

delayed :: (Int -> String) -> (Int -> Array Int) -> Int -> Packet
delayed label values = Packet (label 1) <<< values

reversed :: (Int -> Int) -> Packet
reversed read = (\n -> Packet "pair" [ read 1, n ]) (read 2)

shared :: (Int -> Int) -> Packet
shared read = (\n -> Packet "pair" [ n, n ]) (read 2)

data Chain = Chain (Int -> Chain) Int

loop :: Int -> Int
loop n =
  let next = Chain next <<< identity
  in case next n of
    Chain _ value -> value
