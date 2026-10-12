package
{
   import Game.System.GameObject.Character.Gorilla;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1681")]
   public dynamic class gorila_mc extends Gorilla
   {
      
      public function gorila_mc()
      {
         super();
         addFrameScript(43,this.frame44,83,this.frame84,193,this.frame194,214,this.frame215,224,this.frame225,235,this.frame236,256,this.frame257,325,this.frame326);
      }
      
      internal function frame44() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame84() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame194() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame215() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame225() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame236() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame257() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame326() : *
      {
         stop();
      }
   }
}

