-- @inline export bits never
module Main where

import Prelude

import Control.Extend (extend, duplicate)
import Data.Array.NonEmpty as NonEmptyArray
import Data.Foldable (foldl, foldr)
import Data.Int.Bits (and, complement, or, shl, shr, xor, zshr, (.&.), (.|.), (.^.))
import Data.Maybe (Maybe(..))
import Data.Semigroup.Foldable (foldl1, foldr1)
import Data.Semigroup.Traversable (traverse1)
import Data.Traversable (sum)
import Effect (Effect)
import Effect.Console (log)

bits :: Int -> Int -> Array Int
bits x y = [ and x y, or x y, xor x y, shl x y, shr x y, zshr x y, complement x ]

main :: Effect Unit
main = do
  log (show (bits (-7) 33))
  log (show (bits (-1) 32))
  log (show (bits 5 (-1)))
  log (show [ and 12 10, or 12 10, xor 12 10, 12 .&. 6, 12 .|. 3, 12 .^. 5 ])
  log (show [ shl 1 4, shl 1 31, shl 1 33, shl (-3) 2 ])
  log (show [ shr (-16) 2, shr 256 4, shr 5 32 ])
  log (show [ zshr (-16) 28, zshr 256 4, zshr (-1) 1 ])
  log (show [ complement 0, complement 41, complement (-7) ])

  log (show (extend sum [ 1, 2, 3, 4 ]))
  log (show (duplicate [ "a", "b", "c" ]))
  log (show (extend (\xs -> show xs) ([] :: Array Int)))

  let nonEmpty = NonEmptyArray.cons' 1 [ 2, 3, 4, 5, 6, 7 ]
  log (show (foldr1 (\x acc -> "(" <> x <> " " <> acc <> ")") (map show nonEmpty)))
  log (show (foldl1 (\acc x -> "(" <> acc <> " " <> x <> ")") (map show nonEmpty)))
  log (show (foldl1 (-) (NonEmptyArray.singleton 9)))
  log (show (traverse1 (\x -> if x > 0 then Just (x * 10) else Nothing) nonEmpty))
  log (show (traverse1 (\x -> if x > 3 then Just x else Nothing) nonEmpty))
  log (show (traverse1 (\x -> [ x, x + 100 ]) (NonEmptyArray.cons' 1 [ 2 ])))
  log (show (map (\n -> traverse1 Just (NonEmptyArray.range 1 n)) [ 1, 2, 3, 4, 5, 9 ]))
  log (show (foldl (+) 0 nonEmpty) <> " " <> show (foldr (+) 0 nonEmpty))
