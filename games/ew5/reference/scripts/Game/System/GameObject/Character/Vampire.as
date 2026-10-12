package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Vampire extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Vampire()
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
            if(this.currentFrame == 58 || this.currentFrame == 63)
            {
               if(setHitTest(this,this.boxHit,1,0.1,"stun",0,1,0))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.slashEffect(clip.x - 60,clip.y - 40,1,-1);
                  }
                  else
                  {
                     mGF.effectMgr.slashEffect(clip.x + 60,clip.y - 40,1,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_slash",0.4);
               }
            }
            if(this.currentFrame == 77)
            {
               if(setHitTest(this,this.boxHit,3,1,"stun",0.6,3,0.5))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.slashEffect(clip.x - 60,clip.y - 40,1.5,-1);
                  }
                  else
                  {
                     mGF.effectMgr.slashEffect(clip.x + 60,clip.y - 40,1.5,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_slash2",0.6);
               }
            }
            if(this.currentFrame == 75)
            {
               mGF.soundMgr.playSoundEffect("se_swing2",0.5);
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

