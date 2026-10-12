package
{
   import Game.Manager.Effect.Hit.BloodSpurt;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4290")]
   public dynamic class blood_spurt_black_mc extends BloodSpurt
   {
      
      public function blood_spurt_black_mc()
      {
         super();
         addFrameScript(13,this.frame14);
      }
      
      internal function frame14() : *
      {
         stop();
      }
   }
}

