package
{
   import Game.Manager.Effect.Hit.ClipAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4386")]
   public dynamic class hit_magic_mc extends ClipAnim
   {
      
      public function hit_magic_mc()
      {
         super();
         addFrameScript(12,this.frame13);
      }
      
      internal function frame13() : *
      {
         stop();
      }
   }
}

