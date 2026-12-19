module Main (scoped, nested) where

import Prelude

import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect (None)

type Action = Eff None String Unit

worker :: Action -> Action
worker cleanup = Eff.async \_ -> pure cleanup

scoped :: Action -> Action -> Action -> Action
scoped first second body = Eff.supervise do
  _ <- Eff.fork (worker first)
  _ <- Eff.fork (Eff.fork (worker second))
  body

nested :: Action -> Action -> Action -> Action
nested outer inner between = Eff.supervise do
  _ <- Eff.fork (worker outer)
  _ <- Eff.supervise (Eff.fork (worker inner))
  between
