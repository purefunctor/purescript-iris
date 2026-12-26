module Main where

class Foo a where
  -- | Apply foo.
  -- |
  -- |     foo x
  -- |       y
  foo :: a -> a

data T
  -- | First.
  = First
  -- | Second.
  | Second
  -- | Before the separator.
  | -- | Third.
    Third
  | Fourth

example = [foo First, Second, Third, Fourth]
--         $   $      $       $      $

choices = [ ]
--         +
