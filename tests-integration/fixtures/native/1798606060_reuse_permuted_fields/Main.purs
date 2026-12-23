module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data Box = Box Int
data Donor = Donor Box
data Triple = Original Box Box Box | Updated Box Box Box
data Pair = Pair Triple Box

build :: Int -> Triple
build n = Original (Box n) (Box (n + 1)) (Box (n + 2))

encode :: Triple -> Int
encode (Original (Box a) (Box b) (Box c)) = 100 * a + 10 * b + c
encode (Updated (Box a) (Box b) (Box c)) = 1000 + 100 * a + 10 * b + c

update :: Triple -> Int
update triple = encode case triple of
  Original _ b c -> Updated c b c
  other -> other

increment :: Box -> Box
increment (Box n) = Box (n + 1)

finish :: Pair -> Int
finish (Pair triple (Box n)) = 10 * encode triple + n

swap :: Triple -> Int
swap triple = finish case triple of
  Original a b c -> Pair (Updated b a c) (increment a)
  other -> Pair other (Box 0)

replace :: Triple -> Donor -> Int
replace triple (Donor x) = encode case triple of
  Original a _ c -> Updated x (increment a) c
  other -> other

main :: Effect Unit
main = do
  log (show (update (build 1)))
  log (show (swap (build 1)))
  log (show (replace (build 1) (Donor (Box 8))))
  let shared = build 4
  log (show (update shared))
  log (show (swap shared))
  log (show (replace shared (Donor (Box 9))))
  log (show (encode shared))
