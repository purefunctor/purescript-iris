module Main where

import Iris.Effect (Environment, getService, type (&))

newtype Console = Console Int

undeclared :: forall services. Environment services -> Console
undeclared = getService

open :: forall tail. Environment (Console & tail) -> Console
open = getService
