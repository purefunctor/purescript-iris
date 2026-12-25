module Main where

import Outer

test1 = chained
--      %  /

test2 :: Shape
--       % /

test3 = Circle
--      % /

test4 :: forall a. Sized a => a -> Int
--                 % /
test4 = size
--      % /

test5 = 1 +++ 2
--        %
