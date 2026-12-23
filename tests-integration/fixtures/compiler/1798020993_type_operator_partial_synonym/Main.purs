module Main where

type Three a b c = a
infixl 6 type Three as +++

type Apply f x = f x
infixr 0 type Apply as $

type Use = Apply (Int +++ Boolean) String

use :: Use
use = 1

viaOperator :: Int +++ Boolean $ String
viaOperator = 1
