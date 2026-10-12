package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Valkyrie extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Valkyrie()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 64)
            {
               if(setHitTest(this,this.boxHit,2,0.4,"stun",0.8,2,0.2))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.fatalEffect(clip.x - 60,clip.y - 50,1.2,-1);
                  }
                  else
                  {
                     mGF.effectMgr.fatalEffect(clip.x + 60,clip.y - 50,1.2,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_slash2",0.5);
               }
            }
            if(this.currentFrame == 97)
            {
               if(setHitTest(this,this.boxHit,3,0.9,"stun",1,5,0.6))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.fatalEffect(clip.x - 70,clip.y - 40,1.5,-1);
                  }
                  else
                  {
                     mGF.effectMgr.fatalEffect(clip.x + 70,clip.y - 40,1.5,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab",0.6);
               }
            }
            if(this.currentFrame == 61)
            {
               mGF.soundMgr.playSoundEffect("se_swing2",0.4);
            }
            if(this.currentFrame == 94)
            {
               mGF.soundMgr.playSoundEffect("se_swing2",0.7);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

