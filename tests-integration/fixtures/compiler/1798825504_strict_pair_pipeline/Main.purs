module Main (update, discard) where

import Prelude

import Data.Tuple (Tuple(..))

type Focus = Tuple Int (Int -> Int)

modify :: (Int -> Int) -> Focus -> Focus
modify transform (Tuple value setter) = Tuple (transform value) setter

update :: (Int -> Int) -> (Int -> Int) -> (Int -> Int) -> Int -> Int
update read transform write n =
  let Tuple value setter = modify transform (Tuple (read n) write)
  in setter value

discard :: (Int -> Int) -> (Int -> Int) -> Int -> Int
discard read transform n =
  let Tuple _ setter = modify transform (Tuple (read n) (_ + 7))
  in setter n
