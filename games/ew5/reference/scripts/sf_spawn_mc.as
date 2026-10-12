package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4239")]
   public dynamic class sf_spawn_mc extends ClipAnim
   {
      
      public function sf_spawn_mc()
      {
         super();
         addFrameScript(21,this.frame22);
      }
      
      internal function frame22() : *
      {
         stop();
      }
   }
}

